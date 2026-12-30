//! The two pages and their routes.
use std::{borrow::Cow, sync::Arc};

use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, header::CACHE_CONTROL},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use runique_i18n::keys::framework::reset::{error, info, label};
use sea_orm::{DatabaseTransaction, DbErr, TransactionTrait};
use serde::Serialize;

use super::{
    config::{ExtraContextFn, PasswordResetConfig, ResetLinkConfig},
    forms::{ForgotPasswordForm, PasswordResetForm},
    mail::{ResetMail, builtin_blocked_body, may_receive_reset_link, send_reset_link},
};
use crate::forms::traits::runique_form::FormAccess;
use crate::forms::traits::runique_form::RuniqueForm;
use crate::{
    aliases::{AEngine, AppResult},
    auth::{
        reset_token::{consume_in_transaction, resolve},
        session::{logout, store::RuniqueSessionStore},
        user::{BuiltinUserEntity, runique_user::RuniqueUser},
    },
    engine::RuniqueEngine,
    forms::ValidationForm,
    http::request::Request,
    macros::context::insert_fields,
    mailer::{Email, mailer_configured},
    schema::pk_type::{Pk, copy_pk},
    security::{
        abuse::rate_limit::RateLimiter,
        password::{PasswordService, on_blocking_thread, password_get},
    },
    translation::{current_lang, t},
};

/// What the "forgot password" page reads.
#[derive(Serialize)]
struct ForgotPage<'a> {
    title: Cow<'static, str>,
    forgot_form: &'a ForgotPasswordForm,
}

/// What the page of the new password reads.
#[derive(Serialize)]
struct ResetPage<'a> {
    title: Cow<'static, str>,
    reset_form: &'a PasswordResetForm,
    /// Only once the password is changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    reset_done: Option<bool>,
    token: &'a str,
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
    request.context.insert("lang", &current_lang().code());

    let form = match ValidationForm::try_form(form, request).await {
        Ok(validated) => validated.into_form(),
        Err(form) => {
            apply_extra_context(request, &config.extra_context).await;
            insert_fields(
                &mut request.context,
                &ForgotPage {
                    title: t(label::FORGOT_TITLE),
                    forgot_form: &form,
                },
            );
            return request.render(template);
        }
    };

    // No mailer (debug only: production refuses to boot without one): the
    // same message for every address, so it tells nothing of an account.
    if !mailer_configured() {
        crate::log::auth::password_reset_without_mailer();
        request
            .notices
            .error(t(error::UNAVAILABLE).to_string())
            .await;
        return Ok(Redirect::to(forgot_route).into_response());
    }

    let email = form.cleaned::<String>("email").unwrap_or_default();
    let email = email.trim().to_lowercase();

    // Everything that depends on the account runs in the background, its
    // lookup and the token's write included: the page answers the same, in
    // the same time, for every address.
    tokio::spawn(mail_reset_link(
        request.engine.clone(),
        request.public_url(),
        ResetLinkConfig::from(config),
        config.email_template.clone(),
        email,
    ));

    // Security: do not reveal if the email exists or not
    request
        .notices
        .success(t(info::CHECK_INBOX).to_string())
        .await;
    Ok(Redirect::to(forgot_route).into_response())
}

/// Mails a reset link to the account of `email`, if it has one that may ask
/// for it.
async fn mail_reset_link(
    engine: AEngine,
    host: Option<String>,
    link: ResetLinkConfig,
    email_template: Option<String>,
    email: String,
) {
    let Some(user) = BuiltinUserEntity::find_by_email(&engine.db, &email).await else {
        return;
    };
    // Blocked by the staff: no link, only its owner hears about it.
    if !may_receive_reset_link(&user) {
        if mailer_configured() {
            Email::new()
                .to(email)
                .subject(t(label::BLOCKED_SUBJECT).to_string())
                .html(builtin_blocked_body(user.username()))
                .send()
                .await
                .inspect_err(|error| crate::log::auth::blocked_email_not_sent(error))
                .ok();
        }
        return;
    }
    // Production doesn't boot without a base URL: never reached there.
    let Some(host) = host else {
        return;
    };
    let subject = t(label::EMAIL_SUBJECT).to_string();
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
            crate::log::auth::reset_email_sent(&email);
        }
        Err(e) => crate::log::auth::reset_link_not_sent(&e),
    }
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
    request.context.insert("lang", &current_lang().code());

    // Resolve the account bound to this token without consuming it yet.
    let Some(user_id) = resolve(&request.engine.db, &token).await else {
        crate::log::auth::reset_token_invalid_expired();
        return Ok(refuse_link(request).await);
    };
    let Some(user) = BuiltinUserEntity::find_by_id(&request.engine.db, user_id).await else {
        return Ok(refuse_link(request).await);
    };

    let mut form = match ValidationForm::try_form(form, request).await {
        Ok(validated) => validated.into_form(),
        Err(mut form) => {
            if !form.is_submitted() {
                form.forms_mut().add_value("token", &token);
            }
            return render_reset_form(request, &form, &token, config).await;
        }
    };

    let email = form.cleaned::<String>("email").unwrap_or_default();
    if user.email().to_lowercase() != email.trim().to_lowercase() {
        if let Some(field) = form.forms_mut().field_mut("email") {
            field.set_error(t(error::EMAIL_MISMATCH).to_string());
        }
        return render_reset_form(request, &form, &token, config).await;
    }

    let new_password = form.cleaned::<String>("password").unwrap_or_default();
    let new_hash = match hash_new_password(new_password).await {
        Ok(hash) => hash,
        Err(message) => {
            if let Some(field) = form.forms_mut().field_mut("password") {
                field.set_error(message);
            }
            return render_reset_form(request, &form, &token, config).await;
        }
    };

    // Read before the transaction, which must revoke this browser's session too.
    let cookie_id = request.session.id().map(|id| id.to_string());
    let written = replace_password(
        &request.engine.clone(),
        &user.id,
        &token,
        &new_hash,
        cookie_id.as_deref(),
        &email,
    )
    .await;
    match written {
        Ok(()) => {}
        Err(ResetFailure::InvalidLink) => return Ok(refuse_link(request).await),
        Err(ResetFailure::Database(e)) => {
            form.forms_mut().database_error(&e);
            return render_reset_form(request, &form, &token, config).await;
        }
    }

    // Rows gone with the commit: only memory copies are left, and
    // `load` refuses them against the database anyway.
    request.engine.forget_user_sessions(user.id).await;
    logout(&request.session, None)
        .await
        .inspect_err(|error| crate::log::session::session_not_cleared_after_reset(error))
        .ok();
    crate::log::auth::password_reset(&email);
    form.clear();
    apply_extra_context(request, &config.extra_context).await;
    insert_fields(
        &mut request.context,
        &ResetPage {
            title: t(label::SUCCESS_TITLE),
            reset_form: &form,
            reset_done: Some(true),
            token: &token,
        },
    );
    request.render(config.reset_template.as_str())
}

/// A link that leads nowhere, or no longer: a notice, and back to the home page.
async fn refuse_link(request: &mut Request) -> Response {
    request
        .notices
        .error(t(error::INVALID_OR_EXPIRED).to_string())
        .await;
    Redirect::to("/").into_response()
}

/// The hash of `password`, or the message to show on its field. As in
/// `finalize`: the configured rule, then the hash.
async fn hash_new_password(password: String) -> Result<String, String> {
    // The global configuration, the one sign-in verifies with: hashed from
    // the builder's copy, a `password_init` made before `build()` with
    // another one would leave the account unable to sign in.
    let service = PasswordService::new(password_get());
    service.check_typed(&password)?;
    on_blocking_thread(move || service.hash(&password))
        .await
        .map_err(|e| {
            crate::log::auth::password_hash_failed(&e);
            t(error::INVALID_OR_EXPIRED).to_string()
        })
}

/// Why a new password was not written.
enum ResetFailure {
    /// Another request consumed the token first, or it belongs to another account.
    InvalidLink,
    Database(DbErr),
}

/// Consumes the token, writes the password and closes every session of the
/// account, in one transaction.
async fn replace_password(
    engine: &RuniqueEngine,
    user_id: &Pk,
    token: &str,
    new_hash: &str,
    cookie_id: Option<&str>,
    email: &str,
) -> Result<(), ResetFailure> {
    let txn = engine.db.begin().await.map_err(ResetFailure::Database)?;
    match consume_in_transaction(&txn, token).await {
        Ok(Some(consumed)) if consumed == *user_id => {}
        Ok(_) => {
            roll_back(txn).await;
            return Err(ResetFailure::InvalidLink);
        }
        Err(e) => {
            roll_back(txn).await;
            return Err(ResetFailure::Database(e));
        }
    }

    let written = async {
        BuiltinUserEntity::set_password_and_activate_in_transaction(
            &txn,
            copy_pk(user_id),
            new_hash,
        )
        .await?;
        // Without the DB session store, `eihwaz_sessions` may not exist.
        if engine.sessions.database.is_some() {
            RuniqueSessionStore::revoke_in_transaction(&txn, copy_pk(user_id), cookie_id).await?;
        }
        Ok::<(), DbErr>(())
    }
    .await;
    if let Err(e) = written {
        roll_back(txn).await;
        crate::log::auth::password_reset_db_error(email, &e);
        return Err(ResetFailure::Database(e));
    }
    txn.commit().await.map_err(ResetFailure::Database)
}

async fn roll_back(txn: DatabaseTransaction) {
    if let Err(e) = txn.rollback().await {
        crate::log::auth::password_reset_rollback_failed(&e);
    }
}

/// The page of the new password, with the form as it stands: empty, or with
/// the errors of the last try.
async fn render_reset_form(
    request: &mut Request,
    form: &PasswordResetForm,
    token: &str,
    config: &PasswordResetConfig,
) -> AppResult<Response> {
    apply_extra_context(request, &config.extra_context).await;
    insert_fields(
        &mut request.context,
        &ResetPage {
            title: t(label::RESET_TITLE),
            reset_form: form,
            reset_done: None,
            token,
        },
    );
    request.render(config.reset_template.as_str())
}

// ─── Builder — auto-registered routes ──────────────────────────────────────

async fn forgot_view(
    State(config): State<Arc<PasswordResetConfig>>,
    mut request: Request,
) -> AppResult<Response> {
    let form: ForgotPasswordForm = request.form("forgot_password");
    handle_forgot_password(&mut request, form, &config).await
}

async fn reset_view(
    State(config): State<Arc<PasswordResetConfig>>,
    Path(token): Path<String>,
    mut request: Request,
) -> AppResult<Response> {
    let form: PasswordResetForm = request.form("reset_password");
    handle_password_reset(&mut request, form, token, &config).await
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
pub(super) fn reset_route(config: Arc<PasswordResetConfig>, limiter: Arc<RateLimiter>) -> Router {
    use axum::{middleware, routing::any};

    use crate::security::abuse::rate_limit::rate_limit_middleware;

    let reset_path = format!("{}/{{token}}", config.reset_route.trim_end_matches('/'));
    Router::new()
        .route(&reset_path, any(reset_view))
        .with_state(config)
        .route_layer(middleware::from_fn_with_state(
            limiter,
            rate_limit_middleware,
        ))
}

/// The merged forgot + reset router, with rate limiting applied to both routes.
pub fn build_router(config: Arc<PasswordResetConfig>) -> Router {
    use axum::{middleware, routing::any};

    use crate::security::abuse::rate_limit::rate_limit_middleware;

    let limiter = limiter_of(&config);
    let forgot_route = Router::new()
        .route(&config.forgot_route, any(forgot_view))
        .with_state(config.clone())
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
