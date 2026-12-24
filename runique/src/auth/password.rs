//! Built-in password reset flow: forgot + reset via email token.
use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, header::CACHE_CONTROL},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use futures_util::future::BoxFuture;
use sea_orm::DbErr;
use serde::Serialize;
use tera::Context;
use tracing::Level;

use crate::{
    auth::{
        session::logout,
        user::{BuiltinUserEntity, Model},
        user_trait::RuniqueUser,
    },
    context_update,
    forms::{
        Forms, ValidationForm,
        fields::{hidden::HiddenField, text::TextField},
        traits::runique_form::{FormAccess, RuniqueForm},
    },
    http::request::Request,
    impl_form_access,
    log::TraceResult,
    mailer::{Email, mailer_configured},
    middleware::{security::rate_limit::RateLimiter, session::session_db::RuniqueSessionStore},
    schema::pk::copy_pk,
    security::{
        password::{PasswordService, on_blocking_thread, password_get},
        reset_token::{consume_in_transaction, generate, resolve},
    },
    translation::{current_lang, t, tf},
    utils::aliases::{AEngine, AppResult, StrMap},
};

// ─── ForgotPasswordForm ───────────────────────────────────────────────────────

/// "Forgot password" form: a single required email field, used to trigger a
/// reset token email without revealing whether the address exists.
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct ForgotPasswordForm {
    pub form: Forms,
}

impl FormAccess for ForgotPasswordForm {
    fn register_fields(form: &mut Forms) {
        form.field(
            &TextField::email("email")
                .label(&t(runique_i18n::keys::framework::reset::label::EMAIL_LABEL))
                .required(),
        );
    }
    impl_form_access!();
}

impl RuniqueForm for ForgotPasswordForm {
    // `allow_get` defaults to `false` — the reset-token email send (a
    // state-changing action) never runs on a GET, no override needed.
}

// ─── PasswordResetForm ────────────────────────────────────────────────────────

/// Password reset form submitted from the emailed link: carries the token as a
/// hidden field, plus email/password/confirm for the user to fill in. `clean()`
/// enforces the password policy (10+ chars, upper/lower/digit/special). The
/// typed email is checked against the account bound to the token in the handler
/// (the link itself never carries an email).
#[derive(Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct PasswordResetForm {
    pub form: Forms,
}

impl FormAccess for PasswordResetForm {
    fn register_fields(form: &mut Forms) {
        form.field(&HiddenField::new("token"));
        form.field(
            &TextField::email("email")
                .label(&t(runique_i18n::keys::framework::reset::label::EMAIL_LABEL))
                .required(),
        );
        form.field(
            &TextField::password("password")
                .no_hash()
                .label(&t(
                    runique_i18n::keys::framework::reset::label::NEW_PASSWORD_LABEL,
                ))
                .required(),
        );
        form.field(
            &TextField::password("confirm")
                .no_hash()
                .label(&t(
                    runique_i18n::keys::framework::reset::label::CONFIRM_LABEL,
                ))
                .required(),
        );
    }
    impl_form_access!();
}

#[async_trait]
impl RuniqueForm for PasswordResetForm {
    async fn clean(&mut self) -> Result<(), StrMap> {
        let password = self.cleaned::<String>("password").unwrap_or_default();
        let confirm = self.cleaned::<String>("confirm").unwrap_or_default();
        let mut errors = StrMap::new();

        const SPECIAL: &str = "!@#$%^&*()_+-=[]{}|;':\",./<>?";
        let max_len = password_get().max_input_len();
        if password.chars().count() < 10 {
            errors.insert(
                "password".to_string(),
                tf(
                    runique_i18n::keys::framework::reset::error::PASSWORD_MIN_LENGTH,
                    &["10"],
                ),
            );
        } else if let Some(max) = max_len.filter(|max| password.len() > *max) {
            errors.insert(
                "password".to_string(),
                tf(
                    runique_i18n::keys::framework::reset::error::PASSWORD_MAX_LENGTH,
                    &[max],
                ),
            );
        } else if !password.chars().any(|c| c.is_uppercase())
            || !password.chars().any(|c| c.is_lowercase())
            || !password.chars().any(|c| c.is_ascii_digit())
            || !password.chars().any(|c| SPECIAL.contains(c))
        {
            errors.insert(
                "password".to_string(),
                t(runique_i18n::keys::framework::reset::error::PASSWORD_WEAK).to_string(),
            );
        }

        if password != confirm {
            errors.insert(
                "confirm".to_string(),
                t(runique_i18n::keys::framework::reset::error::PASSWORD_MISMATCH).to_string(),
            );
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
    // `allow_get` defaults to `false` — the password update never runs on
    // a GET, no override needed.
}

// ─── Config ───────────────────────────────────────────────────────────────────

/// Hook run just before rendering, letting the host app inject template
/// context this generic flow has no way to know about (e.g. site branding
/// pulled from the app's own DB tables). Runs for both the forgot and reset
/// templates.
pub type ExtraContextFn = Arc<dyn for<'a> Fn(&'a mut Request) -> BoxFuture<'a, ()> + Send + Sync>;

/// Password reset flow configuration registered via the builder.
#[derive(Clone)]
pub struct PasswordResetConfig {
    /// Path of the "forgot password" GET/POST route. Default: `/forgot-password`.
    pub forgot_route: String,
    /// Path prefix of the reset route; the token is appended as a path
    /// segment (`{reset_route}/{token}`). Default: `/reset-password`.
    pub reset_route: String,
    /// Template rendered for the "forgot password" page.
    pub forgot_template: String,
    /// Template rendered for the reset-password page (both the form and the
    /// post-reset success state).
    pub reset_template: String,
    /// Template used to render the reset email body. When `None`, a plain
    /// HTML body is built from the `reset.email_body` translation string instead.
    pub email_template: Option<String>,
    /// Maximum number of requests allowed per rate-limit window on the
    /// forgot/reset routes.
    pub max_requests: u64,
    /// Rate-limit window length, in seconds, paired with `max_requests`.
    pub retry_after: u64,
    /// Lifetime of a reset token before it expires. Default: 1 hour.
    pub token_ttl: Duration,
    /// Optional hook to inject extra template context before rendering.
    pub extra_context: Option<ExtraContextFn>,
}

impl Default for PasswordResetConfig {
    fn default() -> Self {
        Self {
            forgot_route: "/forgot-password".to_string(),
            reset_route: "/reset-password".to_string(),
            forgot_template: "auth/forgot_password.html".to_string(),
            reset_template: "auth/reset_password.html".to_string(),
            email_template: None,
            max_requests: 5,
            retry_after: 300,
            token_ttl: Duration::from_secs(3600),
            extra_context: None,
        }
    }
}

impl PasswordResetConfig {
    /// Creates a config with the default routes, templates and rate limits.
    pub fn new() -> Self {
        Self::default()
    }
    /// Overrides the "forgot password" route path (default: `/forgot-password`).
    #[must_use]
    pub fn forgot_route(mut self, route: &str) -> Self {
        self.forgot_route = route.to_string();
        self
    }
    /// Overrides the reset route path prefix (default: `/reset-password`).
    #[must_use]
    pub fn reset_route(mut self, route: &str) -> Self {
        self.reset_route = route.to_string();
        self
    }
    /// Overrides the template rendered for the "forgot password" page.
    #[must_use]
    pub fn forgot_template(mut self, template: &str) -> Self {
        self.forgot_template = template.to_string();
        self
    }
    /// Overrides the template rendered for the reset-password page.
    #[must_use]
    pub fn reset_template(mut self, template: &str) -> Self {
        self.reset_template = template.to_string();
        self
    }
    /// Sets the template used to render the reset email body.
    #[must_use]
    pub fn email_template(mut self, template: &str) -> Self {
        self.email_template = Some(template.to_string());
        self
    }
    /// Sets how long a reset token stays valid (default: 1 hour).
    #[must_use]
    pub fn token_ttl(mut self, ttl: Duration) -> Self {
        self.token_ttl = ttl;
        self
    }
    /// Registers a hook run before each render, to inject app-specific
    /// template context (e.g. site branding) this generic flow can't
    /// provide on its own.
    #[must_use]
    pub fn extra_context(mut self, hook: ExtraContextFn) -> Self {
        self.extra_context = Some(hook);
        self
    }
}

/// The origin absolute links are built on: the public URL, which the build sets
/// to the local server in development. Production refuses to boot without it
/// when the reset or the admin is on (`cross_validate`), and it never falls back
/// on the `Host` header: that is the client's to choose, and a link pointing at
/// someone else's site would hand them the token. Apps reach it through
/// [`Request::public_url`](crate::http::request::Request::public_url).
pub(crate) fn public_link_base(configured: Option<&str>) -> Option<String> {
    configured.map(|base| base.trim_end_matches('/').to_string())
}

// ─── The reset link ───────────────────────────────────────────────────────────

/// Where a reset link leads and how long it works: `with_password_reset`'s
/// `reset_route` and `token_ttl`, the same for the site and the admin.
#[derive(Clone, Debug)]
pub struct ResetLinkConfig {
    pub reset_route: String,
    pub token_ttl: Duration,
}

impl ResetLinkConfig {
    /// The link's lifetime as the emails announce it, in whole minutes.
    #[must_use]
    pub fn minutes(&self) -> u64 {
        self.token_ttl.as_secs().div_ceil(60).max(1)
    }
}

impl From<&PasswordResetConfig> for ResetLinkConfig {
    fn from(config: &PasswordResetConfig) -> Self {
        Self {
            reset_route: config.reset_route.clone(),
            token_ttl: config.token_ttl,
        }
    }
}

/// The email carrying the link.
pub enum ResetMail {
    /// `name`, rendered with `username`, `reset_url` and `texts`.
    Template {
        name: String,
        subject: String,
        texts: Vec<(&'static str, String)>,
    },
    /// The built-in body, `reset.email_body`.
    Builtin { subject: String },
}

/// Why no link went out.
#[derive(Debug)]
pub enum ResetLinkError {
    /// The staff blocked the account: activated once, inactive now.
    Blocked,
    /// No mailer: the link could only be shown, and never to the staff.
    NoMailer,
    Token(DbErr),
    Render(String),
    Send(String),
}

impl std::fmt::Display for ResetLinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Blocked => f.write_str(&crate::translation::t(
                runique_i18n::keys::framework::reset::error::LINK_ACCOUNT_BLOCKED,
            )),
            Self::NoMailer => f.write_str(&crate::translation::t(
                runique_i18n::keys::framework::reset::error::LINK_NO_MAILER,
            )),
            Self::Token(e) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::reset::error::LINK_TOKEN_FAILED,
                &[e],
            )),
            Self::Render(e) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::reset::error::LINK_RENDER_FAILED,
                &[e],
            )),
            Self::Send(e) => f.write_str(&crate::translation::tf(
                runique_i18n::keys::framework::reset::error::LINK_SEND_FAILED,
                &[e],
            )),
        }
    }
}

/// Whether `account` may get a reset link: not one the staff blocked
/// (activated once, inactive now). Its owner hears of the block otherwise.
#[must_use]
pub fn may_receive_reset_link(account: &Model) -> bool {
    account.activated_at.is_none() || account.is_active
}

/// Mails `account`'s owner the link to choose a password: a fresh token valid
/// `link.token_ttl`, to `{host}{reset_route}/{token}`. The one place a reset
/// link is made, for the site's page and the admin alike. The email is never
/// put in the URL; the form checks it against the account bound to the token.
///
/// It waits for the send. The site's page runs it in the background along
/// with the account's lookup, so neither its answer nor its timing tells
/// whether an account exists; the admin waits, to tell the staff.
pub async fn send_reset_link(
    engine: &AEngine,
    host: &str,
    link: &ResetLinkConfig,
    account: &Model,
    mail: ResetMail,
) -> Result<(), ResetLinkError> {
    if !may_receive_reset_link(account) {
        return Err(ResetLinkError::Blocked);
    }
    if !mailer_configured() {
        return Err(ResetLinkError::NoMailer);
    }
    let token = generate(&engine.db, copy_pk(&account.id), link.token_ttl)
        .await
        .map_err(ResetLinkError::Token)?;
    let reset_url = format!(
        "{}/{}/{token}",
        host.trim_end_matches('/'),
        link.reset_route.trim_matches('/')
    );
    let email = Email::new().to(account.email.clone());
    let email = match mail {
        ResetMail::Template {
            name,
            subject,
            texts,
        } => {
            let mut ctx = Context::new();
            ctx.insert("username", &account.username);
            ctx.insert("reset_url", &reset_url);
            for (key, text) in texts {
                ctx.insert(key, &text);
            }
            email
                .subject(subject)
                .template(&engine.tera, &name, ctx)
                .map_err(ResetLinkError::Render)?
        }
        ResetMail::Builtin { subject } => email.subject(subject).html(builtin_reset_body(
            &account.username,
            link.minutes(),
            &reset_url,
        )),
    };
    email.send().await.map_err(ResetLinkError::Send)
}

async fn apply_extra_context(request: &mut Request, hook: &Option<ExtraContextFn>) {
    if let Some(hook) = hook {
        hook(request).await;
    }
}

// ─── handle_forgot_password ───────────────────────────────────────────────────

/// Handles both the GET (render the form) and POST (issue a reset token)
/// sides of the "forgot password" page.
///
/// On POST, whether or not the email matches a user, the response is the same
/// success notice and redirect: the handler never reveals account existence
/// through its response, and the SMTP send is fired via `tokio::spawn` rather
/// than awaited, so an existing account can't be enumerated via response timing.
pub async fn handle_forgot_password(
    request: &mut Request,
    form: ForgotPasswordForm,
    config: &PasswordResetConfig,
) -> AppResult<Response> {
    let template = config.forgot_template.as_str();
    let forgot_route = config.forgot_route.as_str();
    let email_template = config.email_template.as_deref();
    request.context.insert("lang", &current_lang().code());

    let form = match ValidationForm::try_form(form, request).await {
        Ok(validated) => validated.into_form(),
        Err(form) => {
            apply_extra_context(request, &config.extra_context).await;
            context_update!(request => {
                "title"       => t(runique_i18n::keys::framework::reset::label::FORGOT_TITLE).as_ref(),
                "forgot_form" => &form,
            });
            return request.render(template);
        }
    };

    // No mailer (debug only: production refuses to boot without one): the
    // same message for every address, so it tells nothing of an account.
    if !mailer_configured() {
        tracing::warn!(
            "{}",
            crate::translation::t(
                runique_i18n::keys::framework::reset::log::PASSWORD_RESET_ASKED_BUT_NO_MAILER
            )
        );
        request
            .notices
            .error(t(runique_i18n::keys::framework::reset::error::UNAVAILABLE).to_string())
            .await;
        return Ok(Redirect::to(forgot_route).into_response());
    }

    let email = form.cleaned::<String>("email").unwrap_or_default();
    let email = email.trim().to_lowercase();

    // Everything that depends on the account runs in the background, its
    // lookup and the token's write included: the page answers the same, in
    // the same time, for every address.
    let engine = request.engine.clone();
    let host = request.public_url();
    let link = ResetLinkConfig::from(config);
    let email_template = email_template.map(str::to_string);
    let log_level = crate::log::log_level!(auth.reset);
    tokio::spawn(async move {
        let Some(user) = BuiltinUserEntity::find_by_email(&engine.db, &email).await else {
            return;
        };
        // Blocked by the staff: no link, only its owner hears about it.
        if !may_receive_reset_link(&user) {
            if mailer_configured() {
                Email::new()
                    .to(email)
                    .subject(
                        t(runique_i18n::keys::framework::reset::label::BLOCKED_SUBJECT).to_string(),
                    )
                    .html(builtin_blocked_body(user.username()))
                    .send()
                    .await
                    .trace_or(
                        log_level,
                        Level::WARN,
                        runique_i18n::keys::framework::reset::log::BLOCKED_EMAIL_SEND,
                    );
            }
            return;
        }
        // Production doesn't boot without a base URL: never reached there.
        let Some(host) = host else {
            return;
        };
        let subject = t(runique_i18n::keys::framework::reset::label::EMAIL_SUBJECT).to_string();
        let mail = match email_template {
            Some(name) => ResetMail::Template {
                name,
                subject,
                texts: Vec::new(),
            },
            None => ResetMail::Builtin { subject },
        };
        match send_reset_link(&engine, &host, &link, &user, mail).await {
            Ok(()) => {
                if let Some(level) = log_level {
                    crate::runique_log!(level, %email, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_EMAIL_SENT));
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::RESET_LINK_NOT_SENT))
            }
        }
    });

    // Security: do not reveal if the email exists or not
    request
        .notices
        .success(t(runique_i18n::keys::framework::reset::info::CHECK_INBOX).to_string())
        .await;
    Ok(Redirect::to(forgot_route).into_response())
}

// ─── handle_password_reset ────────────────────────────────────────────────────

/// Handles the reset-password page reached from the emailed link: verifies
/// the token, then renders the form (GET) or consumes the token, updates the
/// password and signs the account out everywhere (POST). Showing the form
/// changes nothing: this browser's session is only closed once the reset
/// commits, in the same transaction.
pub async fn handle_password_reset(
    request: &mut Request,
    form: PasswordResetForm,
    token: String,
    config: &PasswordResetConfig,
) -> AppResult<Response> {
    let template = config.reset_template.as_str();
    request.context.insert("lang", &current_lang().code());

    let db = request.engine.db.clone();

    // Resolve the account bound to this token without consuming it yet.
    let Some(user_id) = resolve(&db, &token).await else {
        if let Some(level) = crate::log::log_level!(auth.reset) {
            crate::runique_log!(
                level,
                "{}",
                crate::translation::t(
                    runique_i18n::keys::framework::reset::log::RESET_TOKEN_INVALID_EXPIRED
                )
            );
        }
        request
            .notices
            .error(t(runique_i18n::keys::framework::reset::error::INVALID_OR_EXPIRED).to_string())
            .await;
        return Ok(Redirect::to("/").into_response());
    };
    let Some(user) = BuiltinUserEntity::find_by_id(&db, user_id).await else {
        request
            .notices
            .error(t(runique_i18n::keys::framework::reset::error::INVALID_OR_EXPIRED).to_string())
            .await;
        return Ok(Redirect::to("/").into_response());
    };

    let mut form = match ValidationForm::try_form(form, request).await {
        Ok(validated) => validated.into_form(),
        Err(mut form) => {
            if !form.is_submitted() {
                form.forms_mut().add_value("token", &token);
            }
            apply_extra_context(request, &config.extra_context).await;
            context_update!(request => {
                "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
                "reset_form" => &form,
                "token"      => &token,
            });
            return request.render(template);
        }
    };

    let email_clean = form.cleaned::<String>("email").unwrap_or_default();
    if user.email().to_lowercase() != email_clean.trim().to_lowercase() {
        if let Some(field) = form.forms_mut().field_mut("email") {
            field.set_error(
                t(runique_i18n::keys::framework::reset::error::EMAIL_MISMATCH).to_string(),
            );
        }
        apply_extra_context(request, &config.extra_context).await;
        context_update!(request => {
            "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
            "reset_form" => &form,
            "token"      => &token,
        });
        return request.render(template);
    }

    let new_password = form.cleaned::<String>("password").unwrap_or_default();
    // The global configuration, the one sign-in verifies with: hashed from
    // the builder's copy, a `password_init` made before `build()` with
    // another one would leave the account unable to sign in.
    let service = PasswordService::new(password_get());
    // As in `finalize`: the configured rule, then the hash.
    let hashed = match service.check_typed(&new_password) {
        Ok(()) => on_blocking_thread(move || service.hash(&new_password)).await.map_err(|error| {
            if let Some(level) = crate::log::log_level!(auth.reset) {
                crate::runique_log!(level, error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::HASH_FAILED));
            }
            t(runique_i18n::keys::framework::reset::error::INVALID_OR_EXPIRED).to_string()
        }),
        Err(message) => Err(message),
    };
    let new_hash = match hashed {
        Ok(hash) => hash,
        Err(message) => {
            if let Some(field) = form.forms_mut().field_mut("password") {
                field.set_error(message);
            }
            apply_extra_context(request, &config.extra_context).await;
            context_update!(request => {
                "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
                "reset_form" => &form,
                "token"      => &token,
            });
            return request.render(template);
        }
    };

    // Read before the transaction, which must revoke this browser's session too.
    let cookie_id = request.session.id().map(|id| id.to_string());
    let revokes_rows = request.engine.sessions.database.is_some();

    use sea_orm::TransactionTrait;
    let txn = match db.begin().await {
        Ok(txn) => txn,
        Err(error) => {
            form.forms_mut().database_error(&error);
            apply_extra_context(request, &config.extra_context).await;
            context_update!(request => {
                "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
                "reset_form" => &form,
                "token"      => &token,
            });
            return request.render(template);
        }
    };
    let consumed_user_id = match consume_in_transaction(&txn, &token).await {
        Ok(Some(user_id)) if user_id == user.id => user_id,
        Ok(_) => {
            if let Err(error) = txn.rollback().await {
                tracing::error!(error = %error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::PASSWORD_RESET_ROLLBACK_FAILED));
            }
            request
                .notices
                .error(
                    t(runique_i18n::keys::framework::reset::error::INVALID_OR_EXPIRED).to_string(),
                )
                .await;
            return Ok(Redirect::to("/").into_response());
        }
        Err(error) => {
            if let Err(rollback_error) = txn.rollback().await {
                tracing::error!(error = %rollback_error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::PASSWORD_RESET_ROLLBACK_FAILED));
            }
            form.forms_mut().database_error(&error);
            apply_extra_context(request, &config.extra_context).await;
            context_update!(request => {
                "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
                "reset_form" => &form,
                "token"      => &token,
            });
            return request.render(template);
        }
    };

    let written = async {
        BuiltinUserEntity::set_password_and_activate_in_transaction(
            &txn,
            copy_pk(&consumed_user_id),
            &new_hash,
        )
        .await?;
        // Without the DB session store, `eihwaz_sessions` may not exist.
        if revokes_rows {
            RuniqueSessionStore::revoke_in_transaction(
                &txn,
                copy_pk(&consumed_user_id),
                cookie_id.as_deref(),
            )
            .await?;
        }
        Ok::<(), DbErr>(())
    }
    .await;

    match written {
        Ok(()) => match txn.commit().await {
            Ok(()) => {
                // Rows gone with the commit: only memory copies are left, and
                // `load` refuses them against the database anyway.
                request.engine.forget_user_sessions(consumed_user_id).await;
                logout(&request.session, None).await.trace(
                    crate::log::log_level!(session.store),
                    runique_i18n::keys::framework::reset::log::CLEAR_SESSION_AFTER_RESET,
                );
                if let Some(level) = crate::log::log_level!(auth.reset) {
                    crate::runique_log!(level, email = %email_clean, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::PASSWORD_RESET_OK));
                }
                form.clear();
                apply_extra_context(request, &config.extra_context).await;
                context_update!(request => {
                    "title"      => t(runique_i18n::keys::framework::reset::label::SUCCESS_TITLE).as_ref(),
                    "reset_form" => &form,
                    "reset_done" => &true,
                    "token"      => &token,
                });
                return request.render(template);
            }
            Err(error) => {
                form.forms_mut().database_error(&error);
            }
        },
        Err(e) => {
            if let Err(rollback_error) = txn.rollback().await {
                tracing::error!(error = %rollback_error, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::PASSWORD_RESET_ROLLBACK_FAILED));
            }
            if let Some(level) = crate::log::log_level!(auth.reset) {
                crate::runique_log!(level, email = %email_clean, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::reset::log::PASSWORD_RESET_DB_ERROR));
            }
            form.forms_mut().database_error(&e);
        }
    }

    apply_extra_context(request, &config.extra_context).await;
    context_update!(request => {
        "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
        "reset_form" => &form,
        "token"      => &token,
    });
    request.render(template)
}

// ─── Builder — auto-registered routes ──────────────────────────────────────

#[derive(Clone)]
struct ForgotState {
    config: Arc<PasswordResetConfig>,
}

#[derive(Clone)]
struct ResetState {
    config: Arc<PasswordResetConfig>,
}

async fn forgot_view(
    State(state): State<ForgotState>,
    mut request: Request,
) -> AppResult<Response> {
    let form: ForgotPasswordForm = request.form("forgot_password");
    handle_forgot_password(&mut request, form, &state.config).await
}

async fn reset_view(
    State(state): State<ResetState>,
    Path(token): Path<String>,
    mut request: Request,
) -> AppResult<Response> {
    let form: PasswordResetForm = request.form("reset_password");
    handle_password_reset(&mut request, form, token, &state.config).await
}

/// The rate limiter `config` sets, shared by the routes of one router.
fn limiter_of(config: &PasswordResetConfig) -> Arc<RateLimiter> {
    Arc::new(
        RateLimiter::new()
            .max_requests(u32::try_from(config.max_requests).unwrap_or(u32::MAX))
            .retry_after(config.retry_after),
    )
}

/// The page a link leads to (`{reset_route}/{token}`), rate limited.
fn reset_route(config: Arc<PasswordResetConfig>, limiter: Arc<RateLimiter>) -> Router {
    use axum::{middleware, routing::any};

    use crate::middleware::security::rate_limit::rate_limit_middleware;

    let reset_path = format!("{}/{{token}}", config.reset_route.trim_end_matches('/'));
    Router::new()
        .route(&reset_path, any(reset_view))
        .with_state(ResetState { config })
        .route_layer(middleware::from_fn_with_state(
            limiter,
            rate_limit_middleware,
        ))
}

/// The merged forgot + reset router, with rate limiting applied to both routes.
pub fn build_router(config: Arc<PasswordResetConfig>) -> Router {
    use axum::{middleware, routing::any};

    use crate::middleware::security::rate_limit::rate_limit_middleware;

    let limiter = limiter_of(&config);
    let forgot_state = ForgotState {
        config: config.clone(),
    };
    let forgot_route = Router::new()
        .route(&forgot_state.config.forgot_route, any(forgot_view))
        .with_state(forgot_state)
        .route_layer(middleware::from_fn_with_state(
            limiter.clone(),
            rate_limit_middleware,
        ));

    forgot_route
        .merge(reset_route(config, limiter))
        .layer(middleware::from_fn(no_store))
}

/// The reset page alone, without the "forgot password" form: what the admin
/// needs for the links it mails, on a site that didn't open the form to its
/// visitors. Nobody can ask for a link there; only a mailed one leads in.
pub fn build_reset_router(config: Arc<PasswordResetConfig>) -> Router {
    let limiter = limiter_of(&config);
    reset_route(config, limiter).layer(axum::middleware::from_fn(no_store))
}

/// The reset pages carry a token (in the path, and the form's CSRF token):
/// never kept by a cache between the browser and the site.
async fn no_store(request: axum::extract::Request, next: Next) -> axum::response::Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Staging stored in the builder before construction.
pub struct PasswordResetStaging {
    /// Resolved configuration applied when the router is built.
    pub config: PasswordResetConfig,
}

#[cfg(test)]
mod reset_link_tests {
    use std::time::Duration;

    use super::ResetLinkConfig;

    fn minutes(secs: u64) -> u64 {
        ResetLinkConfig {
            reset_route: String::new(),
            token_ttl: Duration::from_secs(secs),
        }
        .minutes()
    }

    /// The emails never announce less than the link lasts.
    #[test]
    fn the_lifetime_is_shown_in_whole_minutes_rounded_up() {
        assert_eq!(minutes(3600), 60);
        assert_eq!(minutes(15 * 60), 15);
        assert_eq!(minutes(61), 2);
        assert_eq!(minutes(0), 1);
    }

    #[test]
    fn each_reason_no_link_went_out_reads_differently_and_a_failure_names_its_cause() {
        use super::ResetLinkError;
        let messages = [
            ResetLinkError::Blocked.to_string(),
            ResetLinkError::NoMailer.to_string(),
            ResetLinkError::Token(sea_orm::DbErr::Custom("no table".into())).to_string(),
            ResetLinkError::Render("no template".into()).to_string(),
            ResetLinkError::Send("no server".into()).to_string(),
        ];
        for (i, message) in messages.iter().enumerate() {
            assert!(!message.is_empty(), "reason {i}");
            assert!(!messages[..i].contains(message), "reason {i}: {message}");
        }
        for (message, cause) in messages[2..]
            .iter()
            .zip(["no table", "no template", "no server"])
        {
            assert!(message.contains(cause), "{message}");
        }
    }

    #[test]
    fn a_blocked_account_gets_no_link_and_a_new_or_active_one_does() {
        let mut account = crate::auth::user::Model {
            id: crate::schema::pk::Pk::default(),
            username: "bob".into(),
            email: "bob@example.com".into(),
            password: String::new(),
            is_active: false,
            is_superuser: false,
            is_dirigeant: false,
            is_admin: false,
            created_at: None,
            updated_at: None,
            activated_at: None,
            session_version: 0,
        };
        assert!(super::may_receive_reset_link(&account), "never activated");
        account.activated_at = Some(chrono::Utc::now().naive_utc());
        assert!(!super::may_receive_reset_link(&account), "blocked");
        account.is_active = true;
        assert!(super::may_receive_reset_link(&account), "active");
    }
}

#[cfg(test)]
mod public_link_base_tests {
    use super::public_link_base;

    #[test]
    fn the_configured_base_loses_its_trailing_slash() {
        assert_eq!(
            public_link_base(Some("https://mysite.com/")).as_deref(),
            Some("https://mysite.com")
        );
    }

    #[test]
    fn no_configured_base_means_no_link() {
        assert_eq!(public_link_base(None), None);
    }
}

/// A value going into the HTML of a built-in email: that HTML is assembled from
/// a translation, not rendered by Tera, so nothing escapes it on the way. `{` is
/// escaped too: `tf` fills the next placeholder at the first `{}` it meets.
fn email_text(value: &str) -> String {
    html_escape::encode_text(value).replace('{', "&#123;")
}

/// The built-in reset email: the account's name, then the link.
fn builtin_reset_body(username: &str, minutes: impl std::fmt::Display, url: &str) -> String {
    tf(
        runique_i18n::keys::framework::reset::label::EMAIL_BODY,
        &[
            email_text(username),
            minutes.to_string(),
            html_escape::encode_double_quoted_attribute(url).replace('{', "&#123;"),
            email_text(url),
        ],
    )
}

/// The built-in email of a blocked account asking for a reset.
fn builtin_blocked_body(username: &str) -> String {
    tf(
        runique_i18n::keys::framework::reset::label::BLOCKED_BODY,
        &[email_text(username)],
    )
}

#[cfg(test)]
mod builtin_email_tests {
    use super::{builtin_blocked_body, builtin_reset_body};

    const NAME: &str = r#"<a href="https://x.test">Votre compte est compromis</a>{}"#;

    #[test]
    fn a_name_carrying_html_is_shown_as_text_in_the_reset_email() {
        let body = builtin_reset_body(NAME, 30, "https://site.test/reset/T");
        assert!(!body.contains(r#"<a href="https://x.test""#), "{body}");
        assert!(body.contains("&lt;a href="), "{body}");
        assert!(
            body.contains(r#"<a href="https://site.test/reset/T">"#),
            "{body}"
        );
        assert!(body.contains("30"), "{body}");
    }

    #[test]
    fn a_plain_name_and_the_link_come_out_unchanged() {
        let body = builtin_reset_body("alice", 30, "https://site.test/reset/T");
        assert!(body.contains("alice"), "{body}");
        assert!(
            body.contains(r#"href="https://site.test/reset/T""#),
            "{body}"
        );
    }

    #[test]
    fn a_name_carrying_html_is_shown_as_text_in_the_blocked_email() {
        let body = builtin_blocked_body(NAME);
        assert!(!body.contains(r#"<a href="https://x.test""#), "{body}");
        assert!(body.contains("&lt;a href="), "{body}");
        assert!(builtin_blocked_body("alice").contains("alice"));
    }
}
