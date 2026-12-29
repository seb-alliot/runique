//! `apply_middleware`: lists the middleware entries, checks and sorts them by slot, applies them to the router.
//!
//! ═══════════════════════════════════════════════════════════════
//! Key Runique innovation:
//! The developer configures their middlewares in the order they want.
//! Each middleware has a fixed SLOT (priority).
//! At build time, staging sorts by slot and applies in the
//! optimal order, automatically.
//!
//! CSRF reads/writes a token in the session → it DEPENDS on Session.
//! With raw Axum, if you put CSRF before Session → silent bug.
//! With Runique → it works anyway, the framework reorders.
//!
//! ═══════════════════════════════════════════════════════════════
//!
//! AXUM MODEL:
//!   .layer(A).layer(B).layer(C)
//!   Request execution: C → B → A → Handler
//!   Last added `.layer()` = outermost = first executed
//!
//! OUR STRATEGY:
//!   Low slot (0)   = external = first executed on the request
//!   High slot (120) = internal = closer to the handler
//!
//!   We sort DESCENDING then apply `.layer()` in this order:
//!   the highest slot is applied FIRST (.layer) = the most INTERNAL
//!   the lowest slot is applied LAST (.layer) = the most EXTERNAL
//!
//! RESULT on an incoming request:
//!   → Extensions(0) → TrustedProxies(10) → Compression(20) → CORS(30) → Lang(40)
//!   → ErrorHandler(50) → LangRoute(52) → Host(55) → HttpsRedirect(57) → Custom(60)
//!   → OpenRedirect(70) → SecurityHeaders/CSP(80) → NoCache(90) → Session(100)
//!   → SessionUpgrade(105) → Auth(107) → CSRF(110) → AntiBot(115)
//!   → CustomAfterSession(120) → Handler
//!
//! Host validation sits right after ErrorHandler (still covered by its panic
//! handling) but before Session/Auth/CSRF: a request with a spoofed Host
//! header is rejected before paying for session load, auth lookup and CSRF
//! checks. Moving it any lower than ErrorHandler would remove that panic net.
use std::{cmp::Reverse, collections::HashMap, sync::Arc};

use axum::{self, Router, middleware};
use tower_sessions::cookie::time::Duration;

use super::{MiddlewareStaging, middleware_staging::CustomMiddleware, shared_route::ShareRoute};
use crate::{
    aliases::AEngine,
    auth::session::{
        set_auth_session_ttl_secs,
        store::{CleaningMemoryStore, RuniqueSessionStore},
    },
    config::{lang::SiteLangs, server::SessionConfig},
    engine::SessionStores,
    errors::types::build_error::BuildError,
    middleware::{
        dev_no_cache_middleware,
        engine::extensions_middleware,
        error_handler_middleware,
        lang::{find_lang, lang_route_middleware, site_lang_middleware},
        session::{auth_middleware, session_ttl_upgrade},
    },
    security::{
        anti_bot_middleware, csrf::csrf_middleware, hosts::allowed_hosts::allowed_hosts_middleware,
        https_redirect_middleware, open_redirect_middleware, security_headers_middleware,
        trusted_proxies_middleware,
    },
    translation::{current_lang, tf},
};

// ─── Built-in slots — Guaranteed execution order on the request ───────────────

const SLOT_EXTENSIONS: u16 = 0; // Engine injection (outermost)
const SLOT_TRUSTED_PROXIES: u16 = 10; // Real client IP extraction — before everything
const SLOT_COMPRESSION: u16 = 20; // Compression (external, before any other middleware)
const SLOT_CORS: u16 = 30; // Outside ErrorHandler — OPTIONS preflight never reaches CSRF
const SLOT_LANG: u16 = 40; // Outside ErrorHandler: an error page is in the visitor's language too
const SLOT_ERROR_HANDLER: u16 = 50; // Catches errors of the WHOLE stack
const SLOT_LANG_ROUTE: u16 = 52; // Inside ErrorHandler: its 404 gets the error page
const SLOT_HOST_VALIDATION: u16 = 55; // After ErrorHandler (still caught on panic), before Session/Auth/CSRF cost
const SLOT_HTTPS_REDIRECT: u16 = 57; // After HostValidation: the redirect is built from a checked Host
const SLOT_CUSTOM: u16 = 60; // Dev's `add_custom`, all together, in the order of addition
const SLOT_OPEN_REDIRECT: u16 = 70; // After custom, before CSP — wraps response inspection
const SLOT_SECURITY_HEADERS: u16 = 80;
const SLOT_CACHE: u16 = 90;
const SLOT_SESSION: u16 = 100; // Before CSRF (CSRF depends on it)
const SLOT_SESSION_UPGRADE: u16 = 105; // After Session (reads/writes in session)
const SLOT_AUTH: u16 = 107; // After Session — reads the signed-in account from the DB
const SLOT_CSRF: u16 = 110; // After Session (reads/writes in session)
const SLOT_ANTI_BOT: u16 = 115; // After CSRF — injects honeypot field name extension
const SLOT_CUSTOM_AFTER_SESSION: u16 = 120; // Dev's `add_custom_after_session`: session, account and CSRF are known

// ─── MiddlewareEntry ──────────────────────────────────────────────────────────

struct MiddlewareEntry {
    /// Low (0) = external, first executed. High (100+) = internal, close to the handler.
    slot: u16,
    name: &'static str,
    apply: Box<dyn FnOnce(Router) -> Router + Send>,
}

/// An entry whose middleware takes the engine as its state.
macro_rules! with_engine {
    ($slot:expr, $name:literal, $engine:expr, $handler:expr) => {{
        let engine = $engine.clone();
        MiddlewareEntry {
            slot: $slot,
            name: $name,
            apply: Box::new(move |r: Router| {
                r.layer(middleware::from_fn_with_state(engine, $handler))
            }),
        }
    }};
}

// ─── apply_middleware ────────────────────────────────────────────────────────

impl MiddlewareStaging {
    /// The languages of `.with_lang(vec![…])`, `None` without that call.
    /// Refuses a code no loaded language answers to, as the builder's
    /// `.with_lang("…")` does.
    pub(crate) fn site_langs(&self) -> Result<Option<Arc<SiteLangs>>, BuildError> {
        let Some(codes) = &self.lang else {
            return Ok(None);
        };
        let listed = codes
            .iter()
            .map(|code| find_lang(code))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Arc::new(SiteLangs::new(
            current_lang(),
            listed,
            &self.project_langs,
            self.lang_home.clone(),
        ))))
    }

    /// Builds the full middleware stack and applies it to the router.
    ///
    /// Every middleware is listed below with its fixed slot, in the order a
    /// request goes through them. The stack is then checked (no two on the
    /// same slot), sorted DESCENDING by slot (highest = most internal, applied
    /// first via `.layer()`), and applied.
    pub(crate) fn apply_middleware(
        mut self,
        router: Router,
        engine: AEngine,
    ) -> Result<Router, BuildError> {
        let server = &engine.config.server;
        let dev = engine.config.dev;
        let mut entries = vec![
            with_engine!(SLOT_EXTENSIONS, "Extensions", engine, extensions_middleware),
            // Real client IP from X-Forwarded-For, before everything that reads it
            with_engine!(
                SLOT_TRUSTED_PROXIES,
                "TrustedProxies",
                engine,
                trusted_proxies_middleware
            ),
        ];
        // Compression, before any other middleware
        if let Some(layer) = server.delivery.compression.layer() {
            entries.push(MiddlewareEntry {
                slot: SLOT_COMPRESSION,
                name: "Compression",
                apply: Box::new(move |r| r.layer(layer)),
            });
        }
        // Outside ErrorHandler so an OPTIONS preflight never reaches CSRF/Session
        if let Some(layer) = server.cors_layer(dev) {
            entries.push(MiddlewareEntry {
                slot: SLOT_CORS,
                name: "CORS",
                apply: Box::new(move |r| r.layer(layer)),
            });
        }
        // The visitor's language, for everything inside — error pages included
        if let Some(site) = &engine.config.site_langs {
            entries.push(with_engine!(SLOT_LANG, "Lang", site, site_lang_middleware));
            entries.push(with_engine!(
                SLOT_LANG_ROUTE,
                "LangRoute",
                site,
                lang_route_middleware
            ));
        }
        // Wraps the WHOLE stack, catches all errors
        if server.delivery.error_pages {
            entries.push(MiddlewareEntry {
                slot: SLOT_ERROR_HANDLER,
                name: "ErrorHandler",
                apply: Box::new(|r| r.layer(middleware::from_fn(error_handler_middleware))),
            });
        }
        // After ErrorHandler (panic still caught), before Session/Auth/CSRF so a
        // spoofed Host is rejected before that cost. It also notes the requests
        // of linked hosts, for CSRF.
        if server.domains.checks_host(dev) || !server.domains.linked_hosts(dev).is_empty() {
            entries.push(with_engine!(
                SLOT_HOST_VALIDATION,
                "HostValidation",
                engine,
                allowed_hosts_middleware
            ));
        }
        // HTTPS redirect behind a TLS-terminating proxy. Not with ACME:
        // Runique serves TLS itself there, no request carries `X-Forwarded-Proto`,
        // and its port-80 listener already redirects.
        let acme_active = cfg!(feature = "acme") && server.tls.certificate.automatic;
        if server.tls.redirect_to_https && !acme_active {
            entries.push(with_engine!(
                SLOT_HTTPS_REDIRECT,
                "HttpsRedirect",
                engine,
                https_redirect_middleware
            ));
        }
        // The developer's middlewares, between HttpsRedirect and OpenRedirect
        entries.extend(custom_entry(
            SLOT_CUSTOM,
            "Custom",
            std::mem::take(&mut self.custom_middlewares),
        ));
        // ALWAYS active
        entries.push(with_engine!(
            SLOT_OPEN_REDIRECT,
            "OpenRedirect",
            engine,
            open_redirect_middleware
        ));
        // CSP + nonce + HSTS/X-Frame-Options/etc. — ALWAYS active.
        // `csp_middleware` (formerly slot 31, gated on `enable_csp`) used to also run here,
        // setting the same Content-Security-Policy header without a nonce — since it was
        // applied after this one, its `insert()` silently overwrote the nonce-bearing header
        // from this middleware on every response where `.with_csp()` was used (the normal,
        // documented usage). Removed 2026-09-21: this middleware already covers everything
        // csp_middleware did, correctly.
        entries.push(with_engine!(
            SLOT_SECURITY_HEADERS,
            "SecurityHeaders",
            engine,
            security_headers_middleware
        ));
        if !server.delivery.lets_browser_cache(dev) {
            entries.push(with_engine!(
                SLOT_CACHE,
                "NoCache",
                engine,
                dev_no_cache_middleware
            ));
        }
        entries.push(self.session_entry(&engine));
        entries.push(session_upgrade_entry(server.session.signed_in_duration));
        // Reads the signed-in account from the DB, injects CurrentUser
        entries.push(MiddlewareEntry {
            slot: SLOT_AUTH,
            name: "Auth",
            apply: Box::new(|r| r.layer(axum::middleware::from_fn(auth_middleware))),
        });
        // ALWAYS enabled, after Session
        entries.push(with_engine!(SLOT_CSRF, "CSRF", engine, csrf_middleware));
        // After CSRF — injects the honeypot field name extension
        if server.security.anti_bot_field {
            entries.push(with_engine!(
                SLOT_ANTI_BOT,
                "AntiBot",
                engine,
                anti_bot_middleware
            ));
        }
        // The developer's middlewares that read the session or the account
        entries.extend(custom_entry(
            SLOT_CUSTOM_AFTER_SESSION,
            "CustomAfterSession",
            std::mem::take(&mut self.custom_after_session),
        ));

        check_slots(&entries)?;
        // Descending sort: highest slot → first `.layer()` → most internal.
        // In Axum, last `.layer()` = outermost = first executed on the request.
        entries.sort_by_key(|b| Reverse(b.slot));
        log_stack(&entries);

        // A `ShareRoute` under each middleware: without it, every level
        // copies the whole stack below it on each request.
        Ok(entries.into_iter().fold(router, |router, entry| {
            (entry.apply)(router.layer(ShareRoute))
        }))
    }

    /// The session stores, created once before the engine: the database
    /// store given, and the memory store that backs its authenticated
    /// sessions up in it (none when the developer plugged in their own).
    pub(crate) fn session_stores(
        &self,
        settings: &SessionConfig,
        database: Option<Arc<RuniqueSessionStore>>,
    ) -> SessionStores {
        let memory = self.session_applicator.is_none().then(|| {
            #[cfg_attr(not(feature = "orm"), allow(unused_mut))]
            let mut builder = CleaningMemoryStore::default()
                .with_watermarks(
                    settings.cleanup_starts_at_bytes,
                    settings.new_sessions_refused_at_bytes,
                )
                .with_exclusive_login(settings.one_device_at_a_time);
            #[cfg(feature = "orm")]
            if let Some(database) = &database {
                builder = builder.with_db_fallback(database.clone());
            }
            let store = Arc::new(builder);
            store.spawn_cleanup(tokio::time::Duration::from_secs(
                settings.cleanup_every_seconds,
            ));
            store
        });
        SessionStores { memory, database }
    }

    /// The session layer, before CSRF (CSRF depends on it): the developer's
    /// store, or the engine's memory store, behind the same cookie.
    fn session_entry(&mut self, engine: &AEngine) -> MiddlewareEntry {
        let cookie = engine.config.server.session_cookie(engine.config.dev);
        let applicator = self.session_applicator.take();
        let store_for_layer = engine.sessions.memory.clone();
        MiddlewareEntry {
            slot: SLOT_SESSION,
            name: "Session",
            apply: Box::new(move |r: Router| match applicator {
                Some(apply_fn) => apply_fn(r, cookie),
                None => {
                    let store = store_for_layer
                        .expect("created by `session_stores` when no store is plugged in");
                    r.layer(cookie.layer((*store).clone()))
                }
            }),
        }
    }
}

/// The developer's middlewares of one slot, the first added being the first a
/// request goes through; `None` without any.
fn custom_entry(
    slot: u16,
    name: &'static str,
    middlewares: Vec<CustomMiddleware>,
) -> Option<MiddlewareEntry> {
    (!middlewares.is_empty()).then(|| MiddlewareEntry {
        slot,
        name,
        apply: Box::new(move |router| {
            middlewares
                .into_iter()
                .rev()
                .fold(router, |router, apply| apply(router.layer(ShareRoute)))
        }),
    })
}

/// Upgrades the session's lifetime once the user is signed in.
fn session_upgrade_entry(duration: Duration) -> MiddlewareEntry {
    // Single source of truth: login reads the same value (builder) as this middleware,
    // through the OnceLock set here → cookie/DB/refresh can no longer drift apart (AM3).
    set_auth_session_ttl_secs(duration.whole_seconds());
    MiddlewareEntry {
        slot: SLOT_SESSION_UPGRADE,
        name: "SessionTtlUpgrade",
        apply: Box::new(move |r| {
            r.layer(axum::middleware::from_fn_with_state(
                duration,
                session_ttl_upgrade,
            ))
        }),
    }
}

/// Refuses two middlewares on one slot instead of applying them in an
/// undefined relative order (the exact class of silent bug this slot system
/// exists to prevent; see the CSRF/Session story at the top of this file).
fn check_slots(entries: &[MiddlewareEntry]) -> Result<(), BuildError> {
    let mut seen: HashMap<u16, &'static str> = HashMap::new();
    for entry in entries {
        if let Some(existing) = seen.insert(entry.slot, entry.name) {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::middleware::error::SLOT_COLLISION,
                &[
                    existing.to_string(),
                    entry.name.to_string(),
                    entry.slot.to_string(),
                ],
            )));
        }
    }
    Ok(())
}

fn log_stack(entries: &[MiddlewareEntry]) {
    if let Some(level) = crate::log::log_level!(builder.middleware) {
        crate::runique_log!(
            level,
            count = entries.len(),
            "{}",
            crate::translation::t(runique_i18n::keys::framework::middleware::log::MIDDLEWARE_STACK)
        );
        for entry in entries {
            crate::runique_log!(level, slot = entry.slot, name = %entry.name, "{}", crate::translation::t(runique_i18n::keys::framework::middleware::log::MIDDLEWARE_SLOT));
        }
    }
}

#[cfg(test)]
#[path = "tests/slot_tests.rs"]
mod slot_tests;

#[cfg(all(test, feature = "orm", feature = "sqlite"))]
#[path = "tests/https_redirect_tests.rs"]
mod https_redirect_tests;

#[cfg(all(test, feature = "orm", feature = "sqlite"))]
#[path = "tests/custom_tests.rs"]
mod custom_tests;
