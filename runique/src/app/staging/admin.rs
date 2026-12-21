//! Admin panel staging: configuration, routes, and the registered models.
use axum::routing::MethodRouter;
use tracing::Level;

use crate::{
    admin::{AdminConfig, builder::site::AdminSite, router::AdminView, template::AdminTemplate},
    auth::guard::LoginGuard,
    errors::build::{BuildError, CheckError, CheckReport},
    middleware::{
        lang::{LANG_SEGMENT, SiteLangs},
        security::RateLimiter,
    },
    translation::t,
};

/// An admin route declaration retained from `urlpatterns!` until build.
pub(crate) struct DeclaredAdminRoute {
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) model_key: String,
    pub(crate) handler: MethodRouter,
    pub(crate) overrides: AdminView,
}

/// Whether one address may belong to both routes. On a site of several
/// languages (`langs`), `{lang}` only takes its languages: `/{lang}` leaves
/// `/stats` free, not `/fr`.
fn paths_overlap(left: &str, right: &str, langs: Option<&SiteLangs>) -> bool {
    let left: Vec<_> = left
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    let right: Vec<_> = right
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    for (a, b) in left.iter().zip(right.iter()) {
        if a.starts_with("{*") || b.starts_with("{*") {
            return true;
        }
        if !segments_meet(a, b, langs) {
            return false;
        }
    }
    left.len() == right.len()
}

fn segments_meet(a: &str, b: &str, langs: Option<&SiteLangs>) -> bool {
    let is_param = |segment: &str| segment.starts_with('{') && segment.ends_with('}');
    match (is_param(a), is_param(b)) {
        (true, true) => true,
        (false, false) => a == b,
        (true, false) => param_takes(a, b, langs),
        (false, true) => param_takes(b, a, langs),
    }
}

fn param_takes(param: &str, value: &str, langs: Option<&SiteLangs>) -> bool {
    match langs {
        Some(langs) if param == LANG_SEGMENT => langs.find(value).is_some(),
        _ => true,
    }
}

/// Whether the parameters of a route replacing Detail are the ones a row's
/// link fills: `{id}`, and `{lang}` at most once on a site of several languages.
fn detail_params_are_filled(path: &str, langs: Option<&SiteLangs>) -> bool {
    let (lang, others): (Vec<&str>, Vec<&str>) = path
        .split('/')
        .filter(|part| part.starts_with('{'))
        .partition(|part| langs.is_some() && *part == LANG_SEGMENT);
    others == ["{id}"] && lang.len() <= 1
}

/// Admin panel configuration staged by the builder before the app is built.
/// Disabled by default; enabled and configured by `.with_admin(|a| ...)`.
/// Accounts are those of `eihwaz_users`, let in when active and staff or
/// superuser.
pub struct AdminStaging {
    /// Resolved admin configuration: route prefix, page size,
    /// rate limiting, login guard and templates.
    pub config: AdminConfig,
    /// Whether the admin panel is mounted at all.
    pub enabled: bool,
    /// Whether `/robots.txt` is generated automatically. Enabled by default.
    pub robots_txt: bool,
    /// `Sitemap:` directive added to the generated `/robots.txt`, if set.
    pub sitemap_url: Option<String>,
    /// Declarative admin views from `urlpatterns!`.
    pub(crate) declared_routes: Vec<DeclaredAdminRoute>,
    /// Paths declared as public routes in the same `urlpatterns!` set.
    pub(crate) public_route_paths: Vec<String>,

    /// Segment mounted in front of the admin (`.prefix()`), empty by default.
    /// Kept apart from `config.prefix` (which holds the admin's own path) so
    /// the two never overwrite each other, whatever the call order.
    pub(crate) mount_prefix: String,

    /// Models registered in the rebuilt admin, in the order they were added;
    /// checked at startup by `validate()`.
    pub(crate) site: AdminSite,
}

/// `secret`, `/secret` and `/secret/` all yield `/secret`; empty stays empty.
fn normalize_segment(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("/{trimmed}")
    }
}

impl AdminStaging {
    /// Creates a disabled `AdminStaging` with default configuration.
    pub fn new() -> Self {
        Self {
            config: AdminConfig::new(),
            enabled: false,
            robots_txt: true,
            sitemap_url: None,
            declared_routes: Vec::new(),
            public_route_paths: Vec::new(),
            mount_prefix: String::new(),
            site: AdminSite::default(),
        }
    }

    /// Disables the automatic generation of `/robots.txt` (enabled by default).
    pub fn no_robots_txt(mut self) -> Self {
        self.robots_txt = false;
        self
    }

    /// Adds a `Sitemap:` directive to the generated `/robots.txt`.
    ///
    /// ```rust,ignore
    /// .with_admin(|a| a.sitemap("https://mysite.com/sitemap.xml"))
    /// ```
    pub fn sitemap(mut self, url: &str) -> Self {
        self.sitemap_url = Some(url.to_string());
        self
    }

    /// Records the admin's own path (`/site-admin`).
    ///
    /// Independent from [`AdminStaging::prefix`]: this sets *where the admin
    /// lives*, `prefix()` sets *what is put in front of it*.
    pub fn path(mut self, path: &str) -> Self {
        self.config.prefix = path.to_string();
        self
    }

    /// Sets the resource display order in the admin navigation.
    ///
    /// ```rust,ignore
    /// .with_admin(|a| a
    ///     .resource_order(["users", "blog", "permissions", "groups"])
    /// )
    /// ```
    /// Unlisted keys appear at the end in their insertion order.
    pub fn resource_order<I, S>(mut self, order: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.config = self.config.resource_order(order);
        self
    }

    /// Sets the site title shown in the admin interface.
    pub fn site_title(mut self, title: &str) -> Self {
        self.config = self.config.site_title(title);
        self
    }
    pub fn site(mut self, f: impl FnOnce(AdminSite) -> AdminSite) -> Self {
        self.site = f(self.site);
        self
    }
    /// Sets the admin's "view site" link, when the public site is served by
    /// another project than the admin. By default it is `/`.
    pub fn view_site_url(mut self, url: &str) -> Self {
        self.config = self.config.view_site_url(url);
        self
    }

    /// Prepends a segment in front of the whole admin, without renaming it.
    ///
    /// The admin's own path comes from [`.path("/site-admin")`](Self::path);
    /// this prefix is mounted in front of it, so `.prefix("secret")` serves it
    /// under `/secret/site-admin/…`. The two are independent: calling them in
    /// either order gives the same result.
    ///
    /// Leading and trailing slashes are optional: `secret`, `/secret` and
    /// `/secret/` are equivalent.
    pub fn prefix(mut self, prefix: &str) -> Self {
        self.mount_prefix = normalize_segment(prefix);
        self
    }

    /// Public base URL of the admin: mount prefix + admin path.
    ///
    /// Single source for every generated link (`admin_prefix` in templates,
    /// `scope_base`, redirects); the router is mounted so that it answers
    /// exactly here.
    pub(crate) fn public_prefix(&self) -> String {
        format!(
            "{}{}",
            self.mount_prefix,
            self.config.prefix.trim_end_matches('/')
        )
    }

    /// Sets the number of entries per page in the list view (default: 10).
    pub fn page_size(mut self, size: u64) -> Self {
        self.config = self.config.page_size(size);
        self
    }

    /// Sets the values each filter group of a list shows before its arrows
    /// (default: 10). A model's own `.list(|l| l.filter_size(n))` wins.
    pub fn filter_size(mut self, size: u64) -> Self {
        self.config = self.config.filter_size(size);
        self
    }

    /// Sets the longest caractere in search  sql.
    pub fn search_max_len(mut self, len: usize) -> Self {
        self.config = self.config.search_max_len(len);
        self
    }

    /// Enables rate limiting on the admin login route.
    ///
    /// ```rust,ignore
    /// .with_admin(|a| a.with_rate_limiter(RateLimiter::new().max_requests(10).retry_after(60)))
    /// ```
    pub fn with_rate_limiter(mut self, limiter: RateLimiter) -> Self {
        self.config = self.config.with_rate_limiter(limiter);
        self
    }

    /// Enables per-account brute-force protection on the admin login.
    ///
    /// ```rust,ignore
    /// .with_admin(|a| a.with_login_guard(LoginGuard::new().max_attempts(5).lockout_secs(300)))
    /// ```
    pub fn with_login_guard(mut self, guard: LoginGuard) -> Self {
        self.config = self.config.with_login_guard(guard);
        self
    }

    /// Disables the admin panel entirely.
    pub fn disable(mut self) -> Self {
        self.enabled = false;
        self.config = self.config.disable();
        self
    }

    /// Enables the admin panel.
    pub fn enable(mut self) -> Self {
        self.enabled = true;
        self
    }

    /// Overrides admin interface templates.
    ///
    /// ```rust,ignore
    /// .with_admin(|a| a
    ///     .templates(|t| t
    ///         .with_list("my_theme/list.html")
    ///         .with_dashboard("my_theme/dashboard.html")
    ///     )
    /// )
    /// ```
    pub fn templates<F: FnOnce(AdminTemplate) -> AdminTemplate>(mut self, f: F) -> Self {
        let current = std::mem::take(&mut self.config.templates);
        self.config.templates = f(current);
        self
    }

    /// Checks the staged configuration when the admin is enabled: the route
    /// prefix must be non-empty and an authentication handler must be set.
    /// A no-op returning `Ok(())` when the admin is disabled.
    pub fn validate(&self) -> Result<(), BuildError> {
        if !self.enabled {
            if !self.declared_routes.is_empty() {
                return Err(BuildError::validation(crate::translation::t(
                    runique_i18n::keys::framework::build::error::ADMIN_ROUTES_WITHOUT_ADMIN,
                )));
            }
            return Ok(());
        }

        let mut report = CheckReport::new();

        if self.config.prefix.is_empty() {
            report.add(
                CheckError::new(
                    "AdminPanel",
                    t(runique_i18n::keys::framework::build::error::ADMIN_PREFIX_EMPTY),
                )
                .with_suggestion(t(
                    runique_i18n::keys::framework::build::hint::ADMIN_PREFIX_EMPTY,
                )),
            );
        }

        // Every link and redirect of the admin is written from this prefix: a
        // parameter in it would stay as it is, `{lang}` like any other.
        let admin_prefix = self.public_prefix();
        if admin_prefix.contains('{') {
            report.add(CheckError::new(
                "AdminPanel",
                crate::translation::tf(
                    runique_i18n::keys::framework::build::error::ADMIN_PREFIX_PARAMETER,
                    &[&admin_prefix],
                ),
            ));
        }

        let langs = self.site.site_langs.as_deref();
        for (index, route) in self.declared_routes.iter().enumerate() {
            if self.site.model(&route.model_key).is_none() {
                report.add(CheckError::new(
                    "AdminPanel",
                    crate::translation::tf(
                        runique_i18n::keys::framework::build::error::ADMIN_ROUTE_UNKNOWN_MODEL,
                        &[route.path.to_string(), route.model_key.to_string()],
                    ),
                ));
            }
            if !route.path.starts_with('/')
                || (route.path != "/" && route.path.ends_with('/'))
                || (route.overrides == AdminView::Detail
                    && !detail_params_are_filled(&route.path, langs))
            {
                report.add(CheckError::new(
                    "AdminPanel",
                    crate::translation::tf(
                        if route.overrides == AdminView::Detail {
                            runique_i18n::keys::framework::build::error::ADMIN_ROUTE_DETAIL_NOT_ABSOLUTE
                        } else {
                            runique_i18n::keys::framework::build::error::ADMIN_ROUTE_NOT_ABSOLUTE
                        },
                        &[&route.path],
                    ),
                ));
            }
            if self
                .public_route_paths
                .iter()
                .any(|path| paths_overlap(path, &route.path, langs))
            {
                report.add(CheckError::new(
                    "AdminPanel",
                    crate::translation::tf(
                        runique_i18n::keys::framework::build::error::ADMIN_ROUTE_OVERLAPS_PUBLIC,
                        &[&route.path],
                    ),
                ));
            }
            if route.path == admin_prefix || route.path.starts_with(&format!("{admin_prefix}/")) {
                report.add(CheckError::new(
                    "AdminPanel",
                    crate::translation::tf(
                        runique_i18n::keys::framework::build::error::ADMIN_ROUTE_OVERLAPS_ADMIN,
                        &[&route.path],
                    ),
                ));
            }
            if self
                .declared_routes
                .iter()
                .take(index)
                .any(|previous| paths_overlap(&previous.path, &route.path, langs))
            {
                report.add(CheckError::new(
                    "AdminPanel",
                    crate::translation::tf(
                        runique_i18n::keys::framework::build::error::ADMIN_ROUTE_TWICE,
                        &[&route.path],
                    ),
                ));
            }
            // `Standalone` replaces nothing: any number of them per model.
            if route.overrides != AdminView::Standalone
                && self.declared_routes.iter().take(index).any(|previous| {
                    previous.model_key == route.model_key && previous.overrides == route.overrides
                })
            {
                report.add(CheckError::new(
                    "AdminPanel",
                    crate::translation::tf(
                        runique_i18n::keys::framework::build::error::ADMIN_VIEW_OVERRIDDEN_TWICE,
                        &[
                            format!("{:?}", route.overrides),
                            route.model_key.to_string(),
                        ],
                    ),
                ));
            }

            if self
                .declared_routes
                .iter()
                .take(index)
                .any(|previous| previous.name == route.name)
            {
                report.add(CheckError::new(
                    "AdminPanel",
                    crate::translation::tf(
                        runique_i18n::keys::framework::build::error::ADMIN_ROUTE_NAME_TWICE,
                        &[&route.name],
                    ),
                ));
            }
        }
        for error in self.site.check() {
            report.add(CheckError::new("AdminPanel", error));
        }

        if report.has_errors() {
            return Err(BuildError::check(report));
        }

        Ok(())
    }

    /// Returns `true` if the admin is disabled, or enabled with a non-empty
    /// route prefix configured.
    /// What the admin serves, written once at boot on the `builder.registry`
    /// channel. Two findings are never silent: a sign-in page without any
    /// limit on password attempts, and list options no page shows yet.
    pub(crate) fn log_boot(&self, dev: bool) {
        let level = crate::log::log_level!(builder.registry);
        if let Some(level) = level {
            crate::runique_log!(
                level,
                prefix = %self.public_prefix(),
                models = self.site.models().count(),
                page_size = self.config.page_size,
                filter_size = self.config.filter_size,
                search_max_len = self.config.search_max_len,
                robots_txt = self.robots_txt,
                sitemap = ?self.sitemap_url,
                "{}",
                t(runique_i18n::keys::admin::log::BOOT_ADMIN)
            );
            for model in self.site.models() {
                let summary = model.boot_summary();
                crate::runique_log!(
                    level,
                    key = model.key(),
                    title = %model.title(),
                    display = summary.display,
                    filters = summary.filters,
                    actions = summary.actions,
                    form_fields = summary.form_fields,
                    "{}", t(runique_i18n::keys::admin::log::BOOT_MODEL)
                );
            }
            for route in &self.declared_routes {
                crate::runique_log!(
                    level,
                    path = %route.path,
                    name = %route.name,
                    model = %route.model_key,
                    overrides = ?route.overrides,
                    "{}", t(runique_i18n::keys::admin::log::BOOT_ROUTE)
                );
            }
        }

        let warn = level.unwrap_or(Level::WARN);
        if !dev && self.config.login_guard.is_none() && self.config.rate_limiter.is_none() {
            crate::runique_log!(warn, "{}", t(runique_i18n::keys::admin::log::BOOT_NO_GUARD));
        }
        for model in self.site.project_models() {
            let without_effect = model.boot_summary().without_effect;
            if !without_effect.is_empty() {
                crate::runique_log!(
                    warn,
                    key = model.key(),
                    options = %without_effect.join(", "),
                    "{}", t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT)
                );
            }
        }
    }

    pub fn is_ready(&self) -> bool {
        if !self.enabled {
            return true;
        }
        !self.config.prefix.is_empty()
    }
}

impl Default for AdminStaging {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod declared_route_tests {
    use std::sync::Arc;

    use super::{AdminStaging, DeclaredAdminRoute, paths_overlap};
    use crate::{admin::router::AdminView, middleware::lang::SiteLangs, translation::Lang};

    /// A site in French and English.
    fn french_english() -> SiteLangs {
        SiteLangs::new(Lang::Fr, vec![Lang::En], &[], None)
    }

    #[test]
    fn a_lang_segment_only_takes_the_languages_of_the_site() {
        let langs = french_english();
        for (a, b) in [
            ("/{lang}", "/fr"),
            ("/en/x", "/{lang}/x"),
            ("/{lang}/x", "/{page}/x"),
            ("/{lang}/{id}", "/fr/42"),
        ] {
            assert!(paths_overlap(a, b, Some(&langs)), "{a} / {b}");
        }
        for (a, b) in [("/{lang}", "/stats"), ("/de/x", "/{lang}/x")] {
            assert!(!paths_overlap(a, b, Some(&langs)), "{a} / {b}");
            assert!(paths_overlap(a, b, None), "one language: {a} / {b}");
        }
        assert!(paths_overlap("/{page}", "/stats", Some(&langs)));
    }

    #[test]
    fn overlapping_paths() {
        for (a, b) in [
            ("/a/b", "/a/b"),
            ("/a/{id}", "/a/42"),
            ("/a/42", "/a/{id}"),
            ("/a/{x}", "/a/{id}"),
            ("/a/{*rest}", "/a/b/c"),
            ("/a/b/c", "/a/{*rest}"),
            ("a/b/", "/a/b"),
        ] {
            assert!(paths_overlap(a, b, None), "{a} / {b}");
        }
        for (a, b) in [
            ("/a/b", "/a/c"),
            ("/a/b", "/a/b/c"),
            ("/a/b/c", "/a/b"),
            ("/a/{id", "/a/42"),
            ("/a/42", "/a/id}"),
        ] {
            assert!(!paths_overlap(a, b, None), "{a} / {b}");
        }
    }

    /// The accounts admin (`users`) is always registered.
    fn staging(routes: &[(&str, &str, AdminView)], public: &[&str]) -> AdminStaging {
        let mut s = AdminStaging::new();
        s.enabled = true;
        s.public_route_paths = public.iter().map(|p| p.to_string()).collect();
        s.declared_routes = routes
            .iter()
            .map(|(path, name, overrides)| DeclaredAdminRoute {
                path: path.to_string(),
                name: name.to_string(),
                model_key: "users".to_string(),
                handler: axum::routing::get(|| async { "" }),
                overrides: *overrides,
            })
            .collect();
        s
    }

    fn errors(routes: &[(&str, &str, AdminView)], public: &[&str]) -> String {
        staging(routes, public)
            .validate()
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
    }

    use AdminView::{Detail, Standalone};

    #[test]
    fn valid_declarations_pass() {
        assert_eq!(
            errors(
                &[
                    ("/accounts/{id}", "a", Detail),
                    ("/report", "b", Standalone),
                    ("/stats", "c", Standalone),
                    ("/administrator", "d", Standalone),
                ],
                &["/other"],
            ),
            ""
        );
    }

    #[test]
    fn a_path_must_be_absolute_without_trailing_slash() {
        for path in ["report", "/report/"] {
            assert!(
                errors(&[(path, "a", Standalone)], &[]).contains("must be an absolute path"),
                "{path}"
            );
        }
    }

    #[test]
    fn a_detail_override_needs_exactly_one_id() {
        for path in [
            "/accounts",
            "/accounts/{id}/{id}",
            "/accounts/{id}/tab/{tab}",
            "/accounts/{x}",
        ] {
            assert!(
                errors(&[(path, "a", Detail)], &[]).contains("exactly one `{id}`"),
                "{path}"
            );
        }
    }

    fn errors_by_language(routes: &[(&str, &str, AdminView)], public: &[&str]) -> String {
        let mut s = staging(routes, public);
        s.site.site_langs = Some(Arc::new(french_english()));
        s.validate()
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
    }

    #[test]
    fn a_home_page_by_language_leaves_the_admin_routes_free() {
        let stats = [("/stats", "a", Standalone)];
        assert_eq!(errors_by_language(&stats, &["/{lang}"]), "");
        let french = [("/fr", "a", Standalone)];
        assert!(errors_by_language(&french, &["/{lang}"]).contains("overlaps a public route"));
    }

    #[test]
    fn a_detail_override_takes_a_lang_on_a_site_of_several_languages() {
        let by_language = [("/{lang}/accounts/{id}", "a", Detail)];
        assert_eq!(errors_by_language(&by_language, &[]), "");
        assert!(errors(&by_language, &[]).contains("exactly one `{id}`"));
        for path in [
            "/{lang}/accounts",
            "/{lang}/{lang}/{id}",
            "/{lang}/{tab}/{id}",
        ] {
            assert!(
                errors_by_language(&[(path, "a", Detail)], &[]).contains("exactly one `{id}`"),
                "{path}"
            );
        }
    }

    #[test]
    fn a_parameter_in_the_admin_address_is_refused() {
        for (mount, path) in [
            ("{lang}", "/admin"),
            ("", "/{lang}/admin"),
            ("{x}", "/admin"),
        ] {
            let mut s = AdminStaging::new().enable().path(path).prefix(mount);
            s.site.site_langs = Some(Arc::new(french_english()));
            let error = s
                .validate()
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default();
            assert!(
                error.contains("must be a fixed address"),
                "{mount} {path}: {error}"
            );
        }
    }

    #[test]
    fn a_public_route_on_the_same_path_is_refused() {
        assert!(
            errors(&[("/report/{id}", "a", Standalone)], &["/report/{x}"])
                .contains("overlaps a public route")
        );
    }

    #[test]
    fn the_admin_namespace_is_refused() {
        for path in ["/admin", "/admin/report"] {
            assert!(
                errors(&[(path, "a", Standalone)], &[]).contains("admin URL namespace"),
                "{path}"
            );
        }
    }

    #[test]
    fn the_same_path_twice_is_refused() {
        assert!(
            errors(
                &[("/report", "a", Standalone), ("/report", "b", Standalone)],
                &[]
            )
            .contains("declared more than once")
        );
    }

    #[test]
    fn a_view_overridden_twice_is_refused() {
        assert!(
            errors(
                &[
                    ("/accounts/{id}", "a", Detail),
                    ("/people/{id}", "b", Detail)
                ],
                &[]
            )
            .contains("overridden more than once")
        );
    }

    #[test]
    fn declared_routes_need_the_admin_enabled() {
        let mut s = staging(&[("/report", "a", Standalone)], &[]);
        s.enabled = false;
        let error = s
            .validate()
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(error.contains("the admin is disabled"), "{error}");

        let mut s = staging(&[], &[]);
        s.enabled = false;
        assert!(s.validate().is_ok(), "nothing declared, nothing to refuse");
    }

    #[test]
    fn the_same_name_twice_is_refused() {
        assert!(
            errors(
                &[("/report", "a", Standalone), ("/stats", "a", Standalone)],
                &[]
            )
            .contains("admin route name `a` is declared more than once")
        );
    }
}

#[cfg(test)]
mod readiness_tests {
    use super::AdminStaging;

    #[test]
    fn a_disabled_admin_is_ready_with_or_without_a_prefix() {
        for path in ["", "/admin"] {
            let admin = AdminStaging::new().path(path);
            assert!(!admin.enabled);
            assert!(admin.is_ready(), "{path:?}");
        }
    }

    #[test]
    fn an_enabled_admin_is_ready_only_with_a_prefix() {
        assert!(!AdminStaging::new().enable().path("").is_ready());
        assert!(AdminStaging::new().enable().path("/admin").is_ready());
        assert!(AdminStaging::new().enable().path("/").is_ready());
    }
}

#[cfg(all(test, feature = "sqlite"))]
mod log_boot_tests {
    use serial_test::serial;
    use tracing::Level;
    use tracing_test::traced_test;

    use super::AdminStaging;
    use crate::{
        admin::builder::model_admin::ModelAdmin,
        auth::{
            gate::test_support::fixtures::note::{Column, Entity},
            guard::LoginGuard,
        },
        log::{RuniqueLog, log_init, reset_log_for_test},
        middleware::security::RateLimiter,
        translation::t,
    };

    fn no_guard() -> String {
        t(runique_i18n::keys::admin::log::BOOT_NO_GUARD).into_owned()
    }

    fn options_without_effect() -> String {
        t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT).into_owned()
    }

    fn registry_channel(level: Option<Level>) {
        reset_log_for_test();
        log_init(match level {
            Some(level) => RuniqueLog::new().builder(|b| b.registry(level)),
            None => RuniqueLog::new(),
        });
    }

    fn with_notes(model: ModelAdmin<Entity>) -> AdminStaging {
        AdminStaging::new().site(|site| site.register(model))
    }

    // `logs_contain("")` is false on a silent log, so the negative tests below
    // would pass on an empty text: each warning has a text of its own.
    #[test]
    fn each_warning_has_a_text_of_its_own() {
        assert!(!no_guard().is_empty());
        assert!(!options_without_effect().is_empty());
        assert_ne!(no_guard(), options_without_effect());
    }

    #[traced_test]
    #[test]
    #[serial]
    fn a_production_sign_in_without_any_limit_is_warned() {
        registry_channel(None);
        AdminStaging::new().log_boot(false);
        reset_log_for_test();
        assert!(logs_contain(&no_guard()));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn development_is_not_warned_of_the_missing_limit() {
        registry_channel(None);
        AdminStaging::new().log_boot(true);
        reset_log_for_test();
        assert!(!logs_contain(&no_guard()));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn a_login_guard_alone_is_enough() {
        registry_channel(None);
        AdminStaging::new()
            .with_login_guard(LoginGuard::new())
            .log_boot(false);
        reset_log_for_test();
        assert!(!logs_contain(&no_guard()));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn a_rate_limiter_alone_is_enough() {
        registry_channel(None);
        AdminStaging::new()
            .with_rate_limiter(RateLimiter::new())
            .log_boot(false);
        reset_log_for_test();
        assert!(!logs_contain(&no_guard()));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn both_limits_together_are_not_warned() {
        registry_channel(None);
        AdminStaging::new()
            .with_login_guard(LoginGuard::new())
            .with_rate_limiter(RateLimiter::new())
            .log_boot(false);
        reset_log_for_test();
        assert!(!logs_contain(&no_guard()));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn an_option_no_page_reads_is_warned_with_its_name() {
        registry_channel(None);
        with_notes(ModelAdmin::<Entity>::new().list(|l| l.links([Column::Id]))).log_boot(true);
        reset_log_for_test();
        assert!(logs_contain(&options_without_effect()));
        assert!(logs_contain("options=links"));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn a_model_without_such_options_is_not_warned() {
        registry_channel(None);
        with_notes(ModelAdmin::<Entity>::new()).log_boot(true);
        reset_log_for_test();
        assert!(!logs_contain(&options_without_effect()));
        assert!(!logs_contain("options="));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn the_registry_channel_traces_what_the_admin_serves() {
        registry_channel(Some(Level::INFO));
        with_notes(ModelAdmin::<Entity>::new().list(|l| l.display([Column::Id])))
            .page_size(7)
            .log_boot(true);
        reset_log_for_test();
        assert!(logs_contain(&t(runique_i18n::keys::admin::log::BOOT_ADMIN)));
        assert!(logs_contain("page_size=7"));
        assert!(logs_contain(&t(runique_i18n::keys::admin::log::BOOT_MODEL)));
        assert!(logs_contain("key=\"notes\"") || logs_contain("key=notes"));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn the_registry_channel_off_traces_nothing_of_the_admin() {
        registry_channel(None);
        with_notes(ModelAdmin::<Entity>::new())
            .page_size(7)
            .log_boot(true);
        reset_log_for_test();
        assert!(!logs_contain(&t(
            runique_i18n::keys::admin::log::BOOT_ADMIN
        )));
        assert!(!logs_contain("page_size=7"));
        assert!(!logs_contain(&t(
            runique_i18n::keys::admin::log::BOOT_MODEL
        )));
    }
}
