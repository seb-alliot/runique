//! `Request`: what a handler receives, and what it renders its template with.
use std::{str::FromStr, sync::Arc, time::Instant};

use axum::{
    body::Body,
    extract::{FromRequest, FromRequestParts, Path},
    http::{HeaderMap, Request as HttpRequest, StatusCode, method::Method},
    response::{Html, IntoResponse, Response},
};
use sea_orm::{DatabaseTransaction, DbErr, TransactionTrait};
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    auth::{
        current_user::CurrentUser, password::public_link_base, permissions::load_rights,
        session::get_user_id,
    },
    errors::{AppError, ErrorContext},
    flash::Message,
    forms::{
        prisme::extractor::{Prisme, csrf_required, prisme_pipeline},
        traits::runique_form::RuniqueForm,
    },
    http::url_params::UrlParams,
    middleware::{
        lang::LangRoute,
        security::{anti_bot::HoneypotFieldName, csrf::log_refusal},
    },
    schema::pk::Pk,
    security::{
        constants::CSRF_TOKEN_KEY,
        csp_nonce::CspNonce,
        csrf::{CsrfToken, note_token_handed_out},
    },
    templates::loader::TemplateLoader,
    translation::{current_lang, t, tf},
    utils::{
        aliases::{ADb, AEngine, AppResult, StrMap},
        debug_templates_dirs,
    },
};
use tera::Context;
use tower_sessions::Session;
use tracing::error;

// --- TEMPLATE CONTEXT ---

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
        let nonce = ex.get::<CspNonce>().map(|n| n.as_str()).unwrap_or_default();
        let user = ex.get::<CurrentUser>().cloned();
        let honeypot = ex.get::<HoneypotFieldName>().map(|h| h.0.clone());
        let admin_constraint = ex
            .get::<crate::auth::gate::AdminConstraint>()
            .map(|c| c.0.clone());

        let notices = Message {
            session: session.clone(),
        };
        let messages = notices.get_all().await;

        let mut context = Context::new();
        engine.page_defaults.give(&engine.config, &mut context);
        context.insert("lang", current_lang().code());
        // Not handed out yet: `render` says so when the page carries it.
        context.insert(
            "csrf_token",
            &csrf_token
                .masked_unnoted()
                .unwrap_or_else(|_| csrf_token.clone())
                .as_str(),
        );
        context.insert("csp_nonce", nonce);
        context.insert("messages", &messages);
        if let Some(ref u) = user {
            context.insert("current_user", u);
        }

        let path_params = Path::<StrMap>::from_request_parts(&mut parts, state)
            .await
            .map(|Path(p)| p)
            .unwrap_or_default();

        let public_url = engine.config.server.public_url.as_deref();
        engine
            .page_defaults
            .give_images(&engine.config, &mut context);

        context.insert("current_path", parts.uri.path());

        // Only on a `{lang}` route: `{% hreflang %}` fails without it.
        if let Some(route) = parts.extensions.get::<LangRoute>() {
            context.insert("hreflang", &route.alternates(public_url));
        }

        let raw_query = parts.uri.query().unwrap_or_default().to_string();
        let query = serde_urlencoded::from_str::<StrMap>(&raw_query).unwrap_or_default();

        let method = parts.method.clone();
        let headers = parts.headers.clone();

        // Run Prisme pipeline (aegis → CSRF check)
        let req = HttpRequest::from_parts(parts, body);
        let prisme = prisme_pipeline(req, state)
            .await
            .map_err(IntoResponse::into_response)?;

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

/// A page that carries a CSRF field (whatever wrote it: a form, `{% csrf %}`,
/// the `csrf_field` filter or the `csrf_token` function) gets `csrf.js` once,
/// before `</body>`, with the request's nonce: it refreshes the token right
/// before a form is sent (a tab left open, a restart). Left as it is: a page
/// without a CSRF field, one already loading the script, or a fragment with
/// no `</body>`.
fn with_csrf_script(html: String, tera: &tera::Tera, context: &Context) -> String {
    if !html.contains(r#"name="csrf_token""#) || html.contains("js/csrf.js") {
        return html;
    }
    let Some(end) = html.rfind("</body>") else {
        return html;
    };
    match tera.render("csrf_js.html", context) {
        Ok(script) => {
            let mut html = html;
            html.insert_str(end, &script);
            html
        }
        Err(e) => {
            error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::http::log::CSRF_JS_TAG_NOT_RENDERED));
            html
        }
    }
}

/// Tells the CSRF middleware when the page carries the context's CSRF token,
/// wherever the template wrote it (`{% csrf %}`, a `<meta>`, a script): a
/// visitor without a session then gets one, which keeps that token. A page
/// without it opens no session.
fn note_csrf_token_in_page(html: &str, context: &Context) {
    if let Some(token) = context.get(CSRF_TOKEN_KEY).and_then(|v| v.as_str())
        && !token.is_empty()
        && html.contains(token)
    {
        note_token_handed_out();
    }
}

impl Request {
    /// Builds a bare `Request` outside of the normal `FromRequest` extraction path
    /// (e.g. for tests or internally-constructed requests), with empty path/query
    /// params, no user, and `prisme.csrf_valid` fixed to `false` since no body was
    /// ever parsed to validate a CSRF token against.
    pub fn new(engine: AEngine, session: Session, csrf_token: CsrfToken, method: Method) -> Self {
        let mut context = tera::Context::new();
        // The backend cannot be reloaded here because it is shared between requests
        engine.page_defaults.give(&engine.config, &mut context);
        context.insert("lang", current_lang().code());
        // Not handed out yet: `render` says so when the page carries it.
        context.insert(
            "csrf_token",
            &csrf_token
                .masked_unnoted()
                .unwrap_or_else(|_| csrf_token.clone())
                .as_str(),
        );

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

    /// Unique generic rendering to avoid duplication
    pub fn render(&mut self, template: &str) -> AppResult<Response> {
        let timed = crate::log::log_level!(templates.render).map(|level| (level, Instant::now()));
        let html_result = if self.engine.config.dev {
            // In development, Tera is fully reinitialized with the Loader
            // This applies Regex on {% messages %}, {% form.xxx %}, etc.
            match TemplateLoader::init(&self.engine.config, self.engine.url_registry.clone()) {
                Ok(dev_tera) => {
                    let res = dev_tera
                        .render(template, &self.context)
                        .map(|html| with_csrf_script(html, &dev_tera, &self.context));
                    if let Err(ref e) = res {
                        // Detailed log of the Tera error with all sources
                        error!(
                            template = template,
                            error_kind = ?e.kind(),
                            error_message = %e,
                            "{}", crate::translation::t(runique_i18n::keys::framework::http::log::TERA_RENDERING_FAILED_DEVELOPMENT));

                        // Log the full error chain (source)
                        // Uses the source() method from the std::error::Error trait
                        use std::error::Error as StdError;
                        if let Some(source) = e.source() {
                            error!(
                                source_error = %source,
                                "{}", crate::translation::t(runique_i18n::keys::framework::http::log::TERA_ERROR_SOURCE));
                        }
                    }
                    res
                }
                Err(e) => {
                    error!(
                        template = template,
                        error = %e,
                        "{}", crate::translation::t(runique_i18n::keys::framework::http::log::FAILED_INITIALIZE_TEMPLATELOADER_DEVELOPMENT));
                    // The loader boxes Tera's error with its io/path ones: a
                    // syntax error is taken back whole, its report names the
                    // broken template and its line.
                    let tera_error = e.downcast::<tera::Error>().map_or_else(
                        |other| tera::Error::message(other.to_string()),
                        |tera_error| *tera_error,
                    );
                    return Err(AppError::map_tera(
                        tera_error,
                        template,
                        &self.engine.tera,
                        debug_templates_dirs(&self.engine.config),
                    ));
                }
            }
        } else {
            // Production mode: uses the already transformed instance
            self.engine
                .tera
                .render(template, &self.context)
                .map(|html| with_csrf_script(html, &self.engine.tera, &self.context))
        };

        html_result
            .inspect(|html| note_csrf_token_in_page(html, &self.context))
            .inspect(|_| {
                if let Some((level, started)) = timed {
                    crate::runique_log!(
                        level,
                        template = template,
                        duration_ms = crate::log::millis(started.elapsed()),
                        "{}",
                        t(runique_i18n::keys::framework::http::log::PAGE_RENDERED)
                    );
                }
            })
            .map(|html| Html(html).into_response())
            .map_err(|e| {
                AppError::map_tera(
                    e,
                    template,
                    &self.engine.tera,
                    debug_templates_dirs(&self.engine.config),
                )
            })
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
        public_link_base(self.engine.config.server.public_url.as_deref())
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
        let statics = &self.engine.config.static_files;
        forms.cap_uploads_to_server(
            statics
                .max_upload_mb
                .min(statics.max_body_mb)
                .saturating_mul(1024 * 1024),
        );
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

        if !forms.sent_by(self) {
            return form;
        }
        let forms = form.forms_mut();

        if let Some(ref hp_name) = self.honeypot
            && csrf_required(&self.method)
            && self.prisme.data.get(hp_name).is_some_and(|v| !v.is_empty())
        {
            if let Some(level) = crate::log::log_level!(middleware.anti_bot) {
                crate::runique_log!(
                    level,
                    form = name,
                    "{}",
                    crate::translation::t(
                        runique_i18n::keys::framework::forms::log::ANTI_BOT_FILLED
                    )
                );
            }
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
mod admin_constraint_tests {
    use std::sync::Arc;

    use axum::{
        body::Body,
        extract::FromRequest,
        http::{Method, Request as HttpRequest},
    };
    use tower_sessions::{MemoryStore, Session};

    use super::Request;
    use crate::{
        auth::{
            current_user::CurrentUser,
            gate::{
                AdminConstraint,
                test_support::fixtures::{as_rank, pk},
            },
            permissions::rank::Rang,
        },
        config::RuniqueConfig,
        engine::RuniqueEngine,
        forms::{
            form::{Forms, SaveMode},
            traits::runique_form::{FormAccess, RuniqueForm},
        },
        security::csrf::CsrfToken,
        utils::aliases::AEngine,
    };

    struct ProbeForm {
        form: Forms,
    }

    impl FormAccess for ProbeForm {
        fn register_fields(_form: &mut Forms) {}
        crate::impl_form_access!();
    }

    impl RuniqueForm for ProbeForm {}

    async fn engine() -> AEngine {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        Arc::new(RuniqueEngine::new(
            RuniqueConfig::default(),
            tera::Tera::default(),
            conn,
        ))
    }

    fn session() -> Session {
        Session::new(None, Arc::new(MemoryStore::default()), None)
    }

    fn csrf() -> CsrfToken {
        CsrfToken("ab".repeat(32))
    }

    /// The account a form is gated as, `None` when it is open.
    fn gated_as(policy: &SaveMode) -> Option<crate::schema::pk::Pk> {
        match policy {
            SaveMode::Gated { user } => Some(crate::schema::pk::copy_pk(&user.id)),
            SaveMode::Open => None,
        }
    }

    /// The extractor's input: every extension Runique's own layers put, and the
    /// constraint carrying `constrained` when given.
    async fn extracted(method: Method, constrained: Option<CurrentUser>) -> Request {
        let engine = engine().await;
        let mut http = HttpRequest::builder()
            .method(method)
            .uri("/page")
            .body(Body::empty())
            .unwrap();
        let ext = http.extensions_mut();
        ext.insert(engine.clone());
        ext.insert(csrf());
        ext.insert(session());
        if let Some(user) = constrained {
            ext.insert(AdminConstraint(Arc::new(user)));
        }
        Request::from_request(http, &())
            .await
            .unwrap_or_else(|_| panic!("extraction failed"))
    }

    #[tokio::test]
    async fn a_request_built_by_hand_is_not_constrained() {
        let req = Request::new(engine().await, session(), csrf(), Method::GET);
        assert!(req.admin_constraint.is_none());
    }

    #[tokio::test]
    async fn the_extension_makes_the_extracted_request_constrained_as_its_account() {
        let req = extracted(Method::GET, Some(as_rank(7, Rang::Admin))).await;
        assert_eq!(
            req.admin_constraint.clone().as_ref().map(|u| u.id),
            Some(pk(7))
        );
    }

    #[tokio::test]
    async fn without_the_extension_the_extracted_request_is_not_constrained() {
        assert!(
            extracted(Method::GET, None)
                .await
                .admin_constraint
                .is_none()
        );
    }

    #[tokio::test]
    async fn a_constrained_request_builds_forms_gated_as_its_account() {
        let mut req = Request::new(engine().await, session(), csrf(), Method::GET);
        req.admin_constraint = Some(Arc::new(as_rank(7, Rang::Admin)));
        let form = req.form::<ProbeForm>("probe");
        assert_eq!(gated_as(&form.forms().save_mode), Some(pk(7)));
    }

    #[tokio::test]
    async fn an_unconstrained_request_builds_open_forms() {
        let req = Request::new(engine().await, session(), csrf(), Method::GET);
        let form = req.form::<ProbeForm>("probe");
        assert_eq!(gated_as(&form.forms().save_mode), None);
    }

    /// The handler can change `req.user`; the form is still gated as the
    /// account the middleware checked.
    #[tokio::test]
    async fn changing_req_user_does_not_change_the_gated_account() {
        let mut req = extracted(Method::GET, Some(as_rank(7, Rang::Admin))).await;
        req.user = Some(as_rank(9, Rang::Admin));
        let form = req.form::<ProbeForm>("probe");
        assert_eq!(gated_as(&form.forms().save_mode), Some(pk(7)));
    }

    /// A signed-in user outside the constraint gives an open form.
    #[tokio::test]
    async fn a_user_without_the_constraint_builds_open_forms() {
        let mut req = extracted(Method::GET, None).await;
        req.user = Some(as_rank(9, Rang::Admin));
        let form = req.form::<ProbeForm>("probe");
        assert_eq!(gated_as(&form.forms().save_mode), None);
    }

    /// Both policies through the real extraction path, extension to form.
    #[tokio::test]
    async fn the_policy_follows_the_extension_end_to_end() {
        let gated = extracted(Method::GET, Some(as_rank(7, Rang::Admin)))
            .await
            .form::<ProbeForm>("probe");
        assert_eq!(gated_as(&gated.forms().save_mode), Some(pk(7)));
        let open = extracted(Method::GET, None)
            .await
            .form::<ProbeForm>("probe");
        assert_eq!(gated_as(&open.forms().save_mode), None);
    }
}

// Written from a cargo-mutants survivor (2026-12-02).
#[cfg(all(test, feature = "sqlite"))]
mod load_user_rights_tests {
    use std::sync::Arc;

    use axum::http::Method;
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Schema, Set};
    use tower_sessions::{MemoryStore, Session};

    use super::Request;
    use crate::{
        auth::{
            gate::test_support::fixtures::{as_rank, pk},
            permissions::{group, group_rights, rank::Rang, user_groups},
            user,
        },
        config::RuniqueConfig,
        engine::RuniqueEngine,
        security::csrf::CsrfToken,
    };

    /// A request on a database where the admin `pk(1)` holds one right of its
    /// own, reading `plats`, and no one else holds any.
    async fn request() -> Request {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
        conn.execute(&schema.create_table_from_entity(user::Entity))
            .await
            .unwrap();
        conn.execute(&schema.create_table_from_entity(group::Entity))
            .await
            .unwrap();
        conn.execute(&schema.create_table_from_entity(user_groups::Entity))
            .await
            .unwrap();
        conn.execute(&schema.create_table_from_entity(group_rights::Entity))
            .await
            .unwrap();
        for n in [1, 2] {
            user::ActiveModel {
                id: Set(pk(n)),
                username: Set(format!("account{n}")),
                email: Set(format!("account{n}@example.com")),
                password: Set("x".into()),
                is_active: Set(true),
                is_dirigeant: Set(false),
                is_admin: Set(true),
                is_superuser: Set(false),
                ..Default::default()
            }
            .insert(&conn)
            .await
            .unwrap();
        }
        group_rights::ActiveModel {
            user_id: Set(Some(pk(1))),
            resource_key: Set("plats".into()),
            colonne: Set(String::new()),
            can_create: Set(false),
            can_read: Set(true),
            can_read_own: Set(false),
            can_update: Set(false),
            can_update_own: Set(false),
            can_delete: Set(false),
            can_delete_own: Set(false),
            ..Default::default()
        }
        .insert(&conn)
        .await
        .unwrap();
        let engine = Arc::new(RuniqueEngine::new(
            RuniqueConfig::default(),
            tera::Tera::default(),
            conn,
        ));
        Request::new(
            engine,
            Session::new(None, Arc::new(MemoryStore::default()), None),
            CsrfToken("ab".repeat(32)),
            Method::GET,
        )
    }

    #[tokio::test]
    async fn the_rights_reach_the_user_and_the_template() {
        let mut req = request().await;
        req.user = Some(as_rank(1, Rang::Admin));
        req.load_user_rights().await;

        let user = req.user.as_ref().expect("still signed in");
        assert_eq!(user.droits.len(), 1);
        assert_eq!(user.droits[0].resource_key, "plats");
        assert!(user.droits[0].can_read);
        assert!(!user.droits[0].can_update);

        let shown = req.context.get("current_user").expect("in the template");
        assert_eq!(
            shown
                .get_from_path("droits.0.resource_key")
                .and_then(|v| v.as_str()),
            Some("plats")
        );
        assert_eq!(
            shown
                .get_from_path("droits.0.can_read")
                .and_then(|v| v.as_bool()),
            Some(true)
        );
    }

    #[tokio::test]
    async fn an_account_only_gets_its_own_rights() {
        let mut req = request().await;
        req.user = Some(as_rank(2, Rang::Admin));
        req.load_user_rights().await;

        let user = req.user.as_ref().expect("still signed in");
        assert!(user.droits.is_empty());
        assert!(user.groupes.is_empty());
    }

    #[tokio::test]
    async fn without_a_user_nothing_is_loaded() {
        let mut req = request().await;
        req.load_user_rights().await;

        assert!(req.user.is_none());
        assert!(req.context.get("current_user").is_none());
    }
}

#[cfg(test)]
mod csrf_script_tests {
    use tera::{Context, Tera};

    use super::with_csrf_script;

    const SCRIPT: &str = r#"<script nonce="n1" src="/js/csrf.js" defer></script>"#;

    fn tera() -> Tera {
        let mut tera = Tera::default();
        tera.add_raw_template(
            "csrf_js.html",
            r#"<script nonce="{{ csp_nonce }}" src="/js/csrf.js" defer></script>"#,
        )
        .unwrap();
        tera
    }

    fn context() -> Context {
        let mut context = Context::new();
        context.insert("csp_nonce", "n1");
        context
    }

    fn page(body: &str) -> String {
        format!("<html><body>{body}</body></html>")
    }

    const FIELD: &str = r#"<input type="hidden" name="csrf_token" value="t">"#;

    #[test]
    fn a_page_with_a_csrf_field_gets_the_script_once_before_body_end() {
        let out = with_csrf_script(page(FIELD), &tera(), &context());
        assert_eq!(out, page(&format!("{FIELD}{SCRIPT}")));
    }

    #[test]
    fn two_forms_still_get_a_single_script() {
        let out = with_csrf_script(page(&format!("{FIELD}{FIELD}")), &tera(), &context());
        assert_eq!(out.matches("js/csrf.js").count(), 1);
    }

    #[test]
    fn a_page_without_a_csrf_field_is_left_as_it_is() {
        let html = page("<p>hello</p>");
        assert_eq!(with_csrf_script(html.clone(), &tera(), &context()), html);
    }

    #[test]
    fn a_page_already_loading_the_script_is_left_as_it_is() {
        let html = page(&format!("{FIELD}{SCRIPT}"));
        assert_eq!(with_csrf_script(html.clone(), &tera(), &context()), html);
    }

    #[test]
    fn a_fragment_without_body_end_is_left_as_it_is() {
        let html = FIELD.to_string();
        assert_eq!(with_csrf_script(html.clone(), &tera(), &context()), html);
    }

    #[test]
    fn the_script_goes_before_the_last_body_end() {
        let html = format!("<html><body>{FIELD}<pre>&lt;/body&gt;</pre></body></html>");
        let out = with_csrf_script(html, &tera(), &context());
        assert!(out.ends_with(&format!("{SCRIPT}</body></html>")));
    }
}

// Written from a cargo-mutants survivor (2026-12-04): the reason of a refused
// form says whether a token was sent at all.
#[cfg(all(test, feature = "sqlite"))]
mod csrf_refusal_reason_tests {
    use std::sync::Arc;

    use axum::http::{HeaderValue, Method};
    use tower_sessions::{MemoryStore, Session};
    use tracing::Level;
    use tracing_test::traced_test;

    use super::Request;
    use crate::{
        config::RuniqueConfig,
        engine::RuniqueEngine,
        forms::{
            constants::FORM_NAME_KEY,
            form::Forms,
            traits::runique_form::{FormAccess, RuniqueForm},
        },
        log::{RuniqueLog, log_init, reset_log_for_test},
        security::{constants::CSRF_TOKEN_KEY, csrf::CsrfToken},
        translation::t,
    };
    use runique_i18n::keys::framework::csrf::log::{REASON_FORM_MISMATCH, REASON_FORM_MISSING};

    struct ProbeForm {
        form: Forms,
    }

    impl FormAccess for ProbeForm {
        fn register_fields(_form: &mut Forms) {}
        crate::impl_form_access!();
    }

    impl RuniqueForm for ProbeForm {}

    /// A POST of the form `probe` whose token is wrong (`csrf_valid` false),
    /// with or without a token in the body and in the `X-CSRF-Token` header.
    async fn refused_form(in_body: bool, in_header: bool) -> ProbeForm {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        let engine = Arc::new(RuniqueEngine::new(
            RuniqueConfig::default(),
            tera::Tera::default(),
            conn,
        ));
        let mut req = Request::new(
            engine,
            Session::new(None, Arc::new(MemoryStore::default()), None),
            CsrfToken("ab".repeat(32)),
            Method::POST,
        );
        req.prisme
            .data
            .insert(FORM_NAME_KEY.to_string(), "probe".to_string());
        if in_body {
            req.prisme
                .data
                .insert(CSRF_TOKEN_KEY.to_string(), "forged".to_string());
        }
        if in_header {
            req.headers
                .insert("x-csrf-token", HeaderValue::from_static("forged"));
        }
        req.form::<ProbeForm>("probe")
    }

    fn log_csrf() {
        reset_log_for_test();
        log_init(RuniqueLog::new().middleware(|m| m.csrf(Level::WARN)));
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn a_token_in_the_body_only_is_a_mismatch() {
        log_csrf();
        let form = refused_form(true, false).await;
        assert!(logs_contain(&t(REASON_FORM_MISMATCH)));
        assert!(!logs_contain(&t(REASON_FORM_MISSING)));
        assert!(form.forms().force_invalid);
        reset_log_for_test();
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn a_token_in_the_header_only_is_a_mismatch() {
        log_csrf();
        let form = refused_form(false, true).await;
        assert!(logs_contain(&t(REASON_FORM_MISMATCH)));
        assert!(!logs_contain(&t(REASON_FORM_MISSING)));
        assert!(form.forms().force_invalid);
        reset_log_for_test();
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn a_token_in_both_is_a_mismatch() {
        log_csrf();
        refused_form(true, true).await;
        assert!(logs_contain(&t(REASON_FORM_MISMATCH)));
        assert!(!logs_contain(&t(REASON_FORM_MISSING)));
        reset_log_for_test();
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn no_token_at_all_is_missing() {
        log_csrf();
        let form = refused_form(false, false).await;
        assert!(logs_contain(&t(REASON_FORM_MISSING)));
        assert!(!logs_contain(&t(REASON_FORM_MISMATCH)));
        assert!(form.forms().force_invalid);
        reset_log_for_test();
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn a_page_rendered_is_said_when_its_channel_is_on() {
        use runique_i18n::keys::framework::http::log::PAGE_RENDERED;
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        let mut tera = tera::Tera::default();
        tera.add_raw_template("seen.html", "seen").unwrap();
        let mut req = Request::new(
            Arc::new(RuniqueEngine::new(RuniqueConfig::default(), tera, conn)),
            Session::new(None, Arc::new(MemoryStore::default()), None),
            CsrfToken("ab".repeat(32)),
            Method::GET,
        );
        reset_log_for_test();
        assert!(req.render("seen.html").is_ok());
        assert!(!logs_contain(&t(PAGE_RENDERED)), "off until asked");

        log_init(RuniqueLog::new().templates(|l| l.render(Level::INFO)));
        assert!(req.render("seen.html").is_ok());
        reset_log_for_test();
        assert!(logs_contain(&t(PAGE_RENDERED)));
        assert!(logs_contain("seen.html"));
    }
}
