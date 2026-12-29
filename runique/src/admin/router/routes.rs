//! Admin router: builds CRUD routes, login/logout, and attaches authentication middleware.
use std::sync::Arc;

use axum::{
    Extension, Router,
    http::{HeaderName, HeaderValue},
    middleware::{self},
    routing::{get, post},
};
use tower_http::set_header::SetResponseHeaderLayer;

use super::{
    dashboard::{admin_dashboard, admin_dashboard_redirect},
    login::{admin_login_get, admin_login_post, admin_logout},
};
use crate::{
    admin::{
        AdminStaging,
        builder::site::AdminSite,
        config::{AdminConfig, declared_route::DeclaredAdminRoute},
        middleware::{admin_access, declared_route_access},
        router::{AdminPaths, AdminView, refonte_router},
        template::PageSheets,
    },
    auth::login_guard::LoginGuard,
    security::{RateLimiter, rate_limit_middleware},
    urlpatterns,
};

/// Shared admin state carried in an Axum `Extension`: the resolved config
/// (with the public URL prefix already applied) and the optional login guard
/// used by the login route to throttle brute-force attempts.
#[derive(Clone)]
pub struct AdminState {
    pub config: Arc<AdminConfig>,
    pub login_guard: Option<Arc<LoginGuard>>,
    /// Every admin route's path, under the public prefix.
    pub paths: AdminPaths,
    /// Every page's stylesheets, resolved and hashed at boot.
    pub sheets: Arc<PageSheets>,
}

/// Builds the complete admin Axum router: public login routes, protected
/// dashboard/history/logout routes, and the CRUD router of the registered models,
/// all mounted under the resolved public prefix (`mount_prefix` + admin's own
/// `path`) and wrapped with the auth-required, session-loading and
/// `X-Robots-Tag: noindex` layers.
pub fn build_admin_router(admin_staging: AdminStaging, sheets: PageSheets) -> Router {
    // Two independent values, never in competition:
    //   `admin_path`   — the admin's own path (`/site-admin`), from `.routes()`
    //   `mount_prefix` — the segment `.prefix()` puts in front (`/secret`)
    //   `prefix`       — the public base (`/secret/site-admin`), what a visitor types
    //
    // Every admin route is declared through `urlpatterns!`, which registers its
    // name in the URL registry with the literal path given here — so they are
    // all built with the PUBLIC base, otherwise `{% url "admin_login" %}` or
    // `{% link "admin_detail" … %}` resolves to a path the router doesn't serve.
    let admin_path = admin_staging
        .config
        .prefix
        .trim_end_matches('/')
        .to_string();
    let mount_prefix = admin_staging.mount_prefix.clone();
    let prefix = format!("{mount_prefix}{admin_path}");
    let mut config = admin_staging.config;
    config.prefix.clone_from(&prefix);

    let login_guard = config.login_guard.clone();
    let rate_limiter = config.rate_limiter.clone();

    if let Some(limiter) = &rate_limiter {
        limiter.spawn_cleanup(limiter.cleanup_interval());
    }
    if let Some(guard) = &login_guard {
        guard.spawn_cleanup(guard.cleanup_interval());
    }

    let paths = AdminPaths::new(&prefix);
    let admin_state = Arc::new(AdminState {
        config: Arc::new(config),
        login_guard,
        paths: paths.clone(),
        sheets: Arc::new(sheets),
    });

    let public_router = login_routes(&paths, rate_limiter);

    // Protected routes (dashboard + logout)
    let protected_router = urlpatterns! {
        &paths.dashboard => get(admin_dashboard), name = "admin_dashboard",
        &paths.dashboard_redirect => get(admin_dashboard_redirect), name = "admin_dashboard_redirect",
        &paths.logout => post(admin_logout), name = "admin_logout",
    }
    .into_router();

    // Generated pages live under the admin mount. `urlpatterns!` admin routes
    // keep their declared paths and get their own boundary below.
    let declared_routes = admin_staging.declared_routes;
    let mut site = admin_staging.site;
    for route in &declared_routes {
        if route.overrides == AdminView::Detail {
            site.override_view(route.model_key.clone(), route.overrides, route.path.clone());
        }
    }
    let site = Arc::new(site);
    let generated_router = refonte_router(&paths, site.clone());
    let declared_router = declared_routes_router(declared_routes, &site);

    // Assembly: (public + (protected + generated) behind the admin's own
    // middlewares) + declared routes behind theirs.
    public_router
        .merge(
            protected_router
                .merge(generated_router)
                .layer(middleware::from_fn(admin_access))
                .layer(Extension(site)),
        )
        .layer(middleware::from_fn(
            crate::admin::middleware::access::load_admin_user,
        ))
        .merge(declared_router)
        .layer(Extension(admin_state))
        // Keep the admin out of search indexes without ever naming its path in a
        // public file: a `Disallow` in robots.txt would publish the very prefix a
        // dev picked to stay discreet, and it only asks crawlers not to *fetch* —
        // a linked URL can still be listed. This header says "do not index" and
        // applies to every admin response, login page included (it sits above
        // `admin_access`, which covers protected routes only), so redirects,
        // errors and JSON are covered too. `overriding`: no admin page has a
        // legitimate reason to be indexed, so no handler may weaken it.
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex, nofollow"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("cache-control"),
            HeaderValue::from_static("no-store"),
        ))
}

/// The sign-in page, the only public one; its POST is rate limited.
fn login_routes(paths: &AdminPaths, rate_limiter: Option<Arc<RateLimiter>>) -> Router {
    let login_get_route = urlpatterns! {
        &paths.login => get(admin_login_get), name = "admin_login",
    };

    let login_post_route = Router::new().route(&paths.login, post(admin_login_post));

    let login_post_route = if let Some(limiter) = rate_limiter {
        login_post_route.layer(middleware::from_fn_with_state(
            limiter,
            rate_limit_middleware,
        ))
    } else {
        login_post_route
    };

    login_get_route.merge(login_post_route).into_router()
}

/// The admin routes of `urlpatterns!`, at the paths the project declared.
fn declared_routes_router(routes: Vec<DeclaredAdminRoute>, site: &Arc<AdminSite>) -> Router {
    // Outside `load_admin_user` and `admin_access`: at the site's own paths,
    // a refusal must neither reveal the admin's prefix nor close the session.
    // `route_layer`: an unmatched path stays a 404 instead of a redirect. It
    // panics on a router without routes, hence the guard.
    if routes.is_empty() {
        Router::new()
    } else {
        routes
            .into_iter()
            .fold(Router::new(), |router, route| {
                router.route(&route.path, route.handler)
            })
            .route_layer(middleware::from_fn(declared_route_access))
            .route_layer(Extension(site.clone()))
    }
}
