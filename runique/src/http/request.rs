//! `Request`: what a handler receives, and what it renders its template with.
use std::{str::FromStr, sync::Arc};

use axum::{
    body::Body,
    extract::{FromRequest, FromRequestParts, Path},
    http::{HeaderMap, Request as HttpRequest, StatusCode, method::Method},
    response::{IntoResponse, Response},
};
use sea_orm::{DatabaseTransaction, DbErr, TransactionTrait};
use serde::{Serialize, de::DeserializeOwned};
use tera::Context;
use tower_sessions::Session;

use crate::{
    aliases::{ADb, AEngine, AppResult, StrMap},
    auth::{permissions::load_rights, session::get_user_id, user::current_user::CurrentUser},
    config::server::listen::public_url::public_link_base,
    errors::{AppError, ErrorContext},
    flash::{FlashMessage, Message},
    forms::{
        prisme::extractor::{Prisme, prisme_pipeline},
        traits::runique_form::RuniqueForm,
    },
    http::url_params::UrlParams,
    macros::context::insert_fields,
    middleware::lang::{Alternate, LangRoute},
    schema::pk_type::Pk,
    security::{
        abuse::anti_bot::HoneypotFieldName,
        csrf::{CSRF_TOKEN_KEY, CsrfToken, csrf_required, log_refusal},
        headers::csp_nonce::CspNonce,
    },
    translation::{current_lang, t, tf},
};

// --- TEMPLATE CONTEXT ---

/// What any page reads, whether or not a request was extracted for it.
#[derive(Serialize)]
pub(crate) struct BaseContext<'a> {
    pub(crate) lang: &'static str,
    pub(crate) csrf_token: &'a str,
}

/// What a page answering a request reads about it.
#[derive(Serialize)]
pub(crate) struct RequestContext<'a> {
    pub(crate) csp_nonce: &'a str,
    pub(crate) messages: &'a [FlashMessage],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) current_user: Option<&'a CurrentUser>,
    pub(crate) current_path: &'a str,
    /// Only on a `{lang}` route: `{% hreflang %}` fails without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) hreflang: Option<Vec<Alternate>>,
}

/// Request context automatically extracted in handlers via `FromRequest`.
/// Contains the engine, session, flash messages, CSRF token, Tera context,
/// and the Prisme-extracted form data (query params on GET, body on POST).
#[derive(Clone)]
pub struct Request {
    /// Shared application engine.
    pub engine: AEngine,
    /// Session of the current request.
    pub session: Session,
    /// Session flash messages.
    pub notices: Message,
    /// Request CSRF token (masked in the Tera context).
    pub csrf_token: CsrfToken,
    /// Pre-filled Tera context (csrf_token, debug, messages, user…).
    pub context: Context,
    /// HTTP method of the request.
    pub method: Method,
    /// HTTP headers of the request.
    pub headers: HeaderMap,
    /// Path parameters (`/{id}`).
    pub path_params: StrMap,
    /// Raw query string (`?a=1&b=2`), preserved for typed deserialization.
    pub raw_query: String,
    /// Query string parameters.
    pub query: StrMap,
    /// Current user (None if not authenticated).
    pub user: Option<CurrentUser>,
    /// Parsed form data from the request (query params on GET, body on POST).
    /// CSRF is validated; csrf_valid = false signals an invalid token.
    pub prisme: Prisme,
    /// Honeypot field name injected by anti_bot middleware (None if middleware not active).
    pub honeypot: Option<String>,
    /// Inside the admin's constraint, the account its middleware checked:
    /// forms built here save through the gate, as this account.
    pub(crate) admin_constraint: Option<Arc<CurrentUser>>,
}

impl Drop for Request {
    fn drop(&mut self) {
        // The handler has returned: every form has either moved its files out
        // or discarded them. Releasing the directory here removes what is left.
        // A cloned request still holds its own `Arc` until that clone drops too.
        drop(self.prisme.staging.take());
    }
}

impl<S> FromRequest<S> for Request
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: HttpRequest<Body>, state: &S) -> Result<Self, Self::Rejection> {
        let err = |msg: &str| (StatusCode::INTERNAL_SERVER_ERROR, msg.to_string()).into_response();

        let (mut parts, body) = req.into_parts();
        let ex = &parts.extensions;

        let engine = ex.get::<AEngine>().cloned().ok_or_else(|| {
            err(&crate::translation::t(
                runique_i18n::keys::framework::http::error::ENGINE_MISSING,
            ))
        })?;
        let csrf_token = ex.get::<CsrfToken>().cloned().ok_or_else(|| {
            err(&crate::translation::t(
                runique_i18n::keys::framework::http::error::CSRF_MISSING,
            ))
        })?;
        let session = ex.get::<Session>().cloned().ok_or_else(|| {
            err(&crate::translation::t(
                runique_i18n::keys::framework::http::error::SESSION_MISSING,
            ))
        })?;
        let user = ex.get::<CurrentUser>().cloned();
        let honeypot = ex.get::<HoneypotFieldName>().map(|h| h.0.clone());
        let admin_constraint = ex
            .get::<crate::auth::gate::AdminConstraint>()
            .map(|c| c.0.clone());

        let notices = Message {
            session: session.clone(),
        };
        let messages = notices.get_all().await;

        let mut context = base_context(&engine, &csrf_token);

        let path_params = Path::<StrMap>::from_request_parts(&mut parts, state)
            .await
            .map(|Path(p)| p)
            .unwrap_or_default();

        let public_url = engine.config.server.listen.public_url.as_deref();
        engine
            .page_defaults
            .give_images(&engine.config, &mut context);

        let nonce = parts.extensions.get::<CspNonce>();
        let route = parts.extensions.get::<LangRoute>();
        insert_fields(
            &mut context,
            &RequestContext {
                csp_nonce: nonce.map(CspNonce::as_str).unwrap_or_default(),
                messages: &messages,
                current_user: user.as_ref(),
                current_path: parts.uri.path(),
                hreflang: route.map(|route| route.alternates(public_url)),
            },
        );

        let raw_query = parts.uri.query().unwrap_or_default().to_string();
        let query = serde_urlencoded::from_str::<StrMap>(&raw_query).unwrap_or_default();

        let method = parts.method.clone();
        let headers = parts.headers.clone();

        let prisme = if method == Method::GET || method == Method::HEAD {
            Prisme::from_query(query.clone())
        } else {
            // Run Prisme pipeline (aegis → CSRF check)
            let req = HttpRequest::from_parts(parts, body);
            prisme_pipeline(req, state)
                .await
                .map_err(IntoResponse::into_response)?
        };

        Ok(Self {
            engine,
            session,
            notices,
            csrf_token,
            context,
            method,
            headers,
            path_params,
            raw_query,
            query,
            user,
            prisme,
            honeypot,
            admin_constraint,
        })
    }
}

/// What the template of any page gets, before what the request adds.
fn base_context(engine: &AEngine, csrf_token: &CsrfToken) -> Context {
    let mut context = Context::new();
    engine
        .page_defaults
        .insert_defaults(&engine.config, &mut context);
    // Not handed out yet: `render` says so when the page carries it.
    let masked = csrf_token
        .masked_unnoted()
        .unwrap_or_else(|_| csrf_token.clone());
    insert_fields(
        &mut context,
        &BaseContext {
            lang: current_lang().code(),
            csrf_token: masked.as_str(),
        },
    );
    context
}

impl Request {
    /// Builds a bare `Request` outside of the normal `FromRequest` extraction path
    /// (e.g. for tests or internally-constructed requests), with empty path/query
    /// params, no user, and `prisme.csrf_valid` fixed to `false` since no body was
    /// ever parsed to validate a CSRF token against.
    pub fn new(engine: AEngine, session: Session, csrf_token: CsrfToken, method: Method) -> Self {
        let context = base_context(&engine, &csrf_token);

        Self {
            engine,
            session: session.clone(),
            notices: Message { session },
            csrf_token,
            context,
            method,
            headers: HeaderMap::new(),
            path_params: StrMap::new(),
            raw_query: String::new(),
            query: StrMap::new(),
            user: None,
            prisme: Prisme {
                data: Default::default(),
                // RuniqueContext (FromRequestParts) never runs check_csrf — no body access.
                // Fail-closed: only `Request` via `request.form()` can actually validate CSRF.
                csrf_valid: false,
                staging: None,
            },
            honeypot: None,
            admin_constraint: None,
        }
    }

    /// Fluent insertion with builder pattern
    pub fn insert(mut self, key: &str, value: impl Serialize) -> Self {
        // Tera 2 stores keys as `Cow<'static, str>`; the borrowed `&str` of this
        // public signature is owned here so callers keep passing plain `&str`.
        self.context.insert(key.to_string(), &value);
        self
    }

    /// Loads the signed-in user's groups and rights from the database into
    /// `self.user` and the template's `current_user`, for a view that checks a
    /// right (`rights_on`, `can_access_resource`). Not loaded by default:
    /// most pages never look at them.
    pub async fn load_user_rights(&mut self) {
        if let Some(user) = self.user.as_mut() {
            load_rights(&self.engine.db, user).await;
            self.context.insert("current_user", &*user);
        }
    }

    /// Returns a reference to the database connection.
    pub fn db(&self) -> &ADb {
        &self.engine.db
    }

    /// Opens a transaction: shorthand for `request.engine.db.begin()`, without
    /// importing `TransactionTrait`. Every write given it (`form.save(&txn)`)
    /// becomes real at `txn.commit()`; dropping `txn` (any early `return`)
    /// rolls them all back.
    pub async fn db_atomic(&self) -> Result<DatabaseTransaction, DbErr> {
        TransactionTrait::begin(&self.engine.db).await
    }

    /// Base of the absolute links an app sends out (activation, reset, emails):
    /// the public URL set with `.with_public_url()`, or `http://127.0.0.1:{port}`
    /// in development. `None` in production without a public URL: `Host` is the
    /// client's to choose, and a link built on it would carry its token to
    /// someone else's site.
    #[must_use]
    pub fn public_url(&self) -> Option<String> {
        public_link_base(self.engine.config.server.listen.public_url.as_deref())
    }

    /// The id `login` stored in the session; `None` for an anonymous visitor.
    pub async fn user_id(&self) -> Option<Pk> {
        get_user_id(&self.session).await
    }

    /// Returns a path segment as a string slice (`/users/{id}` → `get_path("id")`).
    pub fn get_path(&self, key: &str) -> Option<&str> {
        self.path_params.get(key).map(|s| s.as_str())
    }

    /// Parses a path segment into any type implementing `FromStr`.
    pub fn get_path_as<T: FromStr>(&self, key: &str) -> Option<T> {
        self.path_params.get(key)?.parse().ok()
    }

    /// Returns a query parameter as a string slice (`?page=2` → `get_query("page")`).
    pub fn get_query(&self, key: &str) -> Option<&str> {
        self.query.get(key).map(|s| s.as_str())
    }

    /// Deserializes the full query string into a typed struct deriving
    /// `serde::Deserialize`. Unknown keys are ignored; empty values (`key=`)
    /// are dropped, so an `Option` field gets `None` rather than failing.
    ///
    /// A query string that doesn't fit `T` (`?page=abc` for a `u32`) is a
    /// `400 Bad Request`: `request.query::<Filters>()?` in a handler renders
    /// `400.html` (overridable), with the reason on the debug page.
    pub fn query<T: DeserializeOwned>(&self) -> AppResult<T> {
        let cleaned = self
            .raw_query
            .split('&')
            .filter(|pair| pair.split('=').nth(1).is_none_or(|v| !v.is_empty()))
            .collect::<Vec<_>>()
            .join("&");
        serde_urlencoded::from_str(&cleaned).map_err(|e| {
            Box::new(AppError::new(ErrorContext::bad_request(&tf(
                runique_i18n::keys::framework::app::error::INVALID_QUERY,
                &[e.to_string()],
            ))))
        })
    }

    /// Returns an `UrlParams` combining path and query, to be passed to `form.cleaned()`
    pub fn url_params(&self) -> UrlParams<'_> {
        UrlParams::new(&self.path_params, &self.query)
    }

    /// Constructs the form `T` named `name`, and fills it from the request
    /// only when that request is its own submission (`name` came back in its
    /// hidden `FORM_NAME_KEY` field). Another form of the page, or a first
    /// display, is left as built: it never shows what was typed in another
    /// form, nor that form's CSRF error. `cleaned` then reads nothing: it
    /// never falls back on the URL (`get_path` / `get_query` give those).
    ///
    /// `name` is rendered as that hidden field and prefixes the fields' HTML
    /// ids. Then [`ValidationForm::try_form`](crate::forms::ValidationForm::try_form)
    /// validates it, `save()` writes it.
    pub fn form<T: RuniqueForm>(&self, name: &'static str) -> T {
        let masked = self
            .csrf_token
            .masked()
            .unwrap_or_else(|_| self.csrf_token.clone());
        let mut form = crate::forms::traits::runique_form::build_form::<T>(
            self.engine.tera.clone(),
            masked.as_str(),
        );
        let forms = form.forms_mut();
        forms.set_name(name);
        forms.set_path_params(&self.path_params);
        forms.cap_uploads_to_server(self.engine.config.server.request_size.largest_file_bytes());
        if let Some(nonce) = self.context.get("csp_nonce").and_then(|v| v.as_str())
            && !nonce.is_empty()
        {
            forms.set_csp_nonce(nonce);
        }

        if let Some(user) = &self.admin_constraint {
            forms.save_mode = crate::forms::form::SaveMode::Gated { user: user.clone() };
        }

        if let Some(ref hp_name) = self.honeypot {
            forms.set_honeypot(hp_name);
        }

        if !forms.sent_by(&self.prisme) {
            return form;
        }
        let forms = form.forms_mut();

        if let Some(ref hp_name) = self.honeypot
            && csrf_required(&self.method)
            && self.prisme.data.get(hp_name).is_some_and(|v| !v.is_empty())
        {
            crate::log::middleware::anti_bot_filled(name);
            forms.force_invalid = true;
        }

        // CSRF enforcement: Prisme computes `csrf_valid` but never rejects on its own.
        // Without this, a mutating request with a missing/invalid token silently passes
        // is_valid(). Fail closed on any non-safe method (same policy as the pipeline).
        //
        // `force_invalid` short-circuits `Forms::is_valid()` before field validation
        // ever runs — `HiddenField::validate()`'s own CSRF branch (`csrf.missing`/
        // `csrf.invalid`) never fires this way, and never did (its `expected_value`
        // is set by nothing outside unit tests). Push a message here directly so a
        // failed submission isn't silently indistinguishable from an untouched form —
        // reuses the same key already shown by the admin CSRF check (`admin/router/routes.rs`).
        if csrf_required(&self.method) && !self.prisme.csrf_valid {
            let sent = self.prisme.data.contains_key(CSRF_TOKEN_KEY)
                || self.headers.contains_key("x-csrf-token");
            log_refusal(
                name,
                if sent {
                    runique_i18n::keys::framework::csrf::log::REASON_FORM_MISMATCH
                } else {
                    runique_i18n::keys::framework::csrf::log::REASON_FORM_MISSING
                },
            );
            forms.force_invalid = true;
            forms.errors.push(
                t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned(),
            );
        }

        forms.fill(&self.prisme.data, self.method.clone());
        if csrf_required(&self.method) && !self.prisme.csrf_valid {
            let session_csrf_token = forms.session_csrf_token.clone();
            if let Some(field) = forms.field_mut(CSRF_TOKEN_KEY) {
                field.set_value(&session_csrf_token);
            }
        }
        form
    }
}

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/admin_constraint_tests.rs"]
mod admin_constraint_tests;

// Written from a cargo-mutants survivor (2026-12-02).
#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/load_user_rights_tests.rs"]
mod load_user_rights_tests;

// Written from a cargo-mutants survivor (2026-12-04): the reason of a refused
// form says whether a token was sent at all.
#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/csrf_refusal_reason_tests.rs"]
mod csrf_refusal_reason_tests;
