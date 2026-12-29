//! The two pages and their routes.
use std::sync::Arc;

use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, header::CACHE_CONTROL},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::DbErr;
use tracing::Level;

use super::{
    config::{ExtraContextFn, PasswordResetConfig, ResetLinkConfig},
    forms::{ForgotPasswordForm, PasswordResetForm},
    mail::{ResetMail, builtin_blocked_body, may_receive_reset_link, send_reset_link},
};
use crate::forms::traits::runique_form::FormAccess;
use crate::forms::traits::runique_form::RuniqueForm;
use crate::{
    aliases::AppResult,
    auth::{
        reset_token::{consume_in_transaction, resolve},
        session::{logout, store::RuniqueSessionStore},
        user::{BuiltinUserEntity, runique_user::RuniqueUser},
    },
    context_update,
    forms::ValidationForm,
    http::request::Request,
    log::TraceResult,
    mailer::{Email, mailer_configured},
    schema::pk_type::copy_pk,
    security::{
        abuse::rate_limit::RateLimiter,
        password::{PasswordService, on_blocking_thread, password_get},
    },
    translation::{current_lang, t},
};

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
            return render_reset_form(request, &form, &token, config).await;
        }
    };

    let email_clean = form.cleaned::<String>("email").unwrap_or_default();
    if user.email().to_lowercase() != email_clean.trim().to_lowercase() {
        if let Some(field) = form.forms_mut().field_mut("email") {
            field.set_error(
                t(runique_i18n::keys::framework::reset::error::EMAIL_MISMATCH).to_string(),
            );
        }
        return render_reset_form(request, &form, &token, config).await;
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
            return render_reset_form(request, &form, &token, config).await;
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
            return render_reset_form(request, &form, &token, config).await;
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
            return render_reset_form(request, &form, &token, config).await;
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

    render_reset_form(request, &form, &token, config).await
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
    context_update!(request => {
        "title"      => t(runique_i18n::keys::framework::reset::label::RESET_TITLE).as_ref(),
        "reset_form" => form,
        "token"      => token,
    });
    request.render(config.reset_template.as_str())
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
pub(super) fn reset_route(config: Arc<PasswordResetConfig>, limiter: Arc<RateLimiter>) -> Router {
    use axum::{middleware, routing::any};

    use crate::security::abuse::rate_limit::rate_limit_middleware;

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

    use crate::security::abuse::rate_limit::rate_limit_middleware;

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
