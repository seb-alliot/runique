// Tests pour csp middleware

use axum::{Router, middleware, routing::get};
use runique::{
    middleware::{
        CspConfig,
        security::csp::{SecurityPolicy, https_redirect_middleware, security_headers_middleware},
    },
    utils::aliases::AEngine,
};

use crate::helpers::{
    assert::{assert_has_header, assert_header_eq, assert_status},
    request,
    server::{build_engine, build_engine_https},
};

#[test]
fn test_security_policy_default() {
    let policy = SecurityPolicy::default();
    assert!(policy.default_src.contains(&"'none'".to_string()));
    assert!(policy.script_src.contains(&"'self'".to_string()));
    assert!(policy.style_src.contains(&"'self'".to_string()));
    assert!(policy.img_src.contains(&"'self'".to_string()));
}

#[test]
fn test_security_policy_strict() {
    let policy = SecurityPolicy::strict();
    assert_eq!(policy.frame_ancestors, vec!["'none'".to_string()]);
}

#[test]
fn test_security_policy_permissive() {
    let policy = SecurityPolicy::permissive();
    assert!(policy.script_src.contains(&"'unsafe-eval'".to_string()));
    assert!(policy.img_src.contains(&"https:".to_string()));
}

#[test]
fn test_csp_config_default_policy() {
    // CspConfig::default() demarre avec SecurityPolicy::default()
    let csp = CspConfig::default();
    assert!(csp.get_policy().default_src.contains(&"'none'".to_string()));
}

#[test]
fn test_to_header_value_basic() {
    let policy = SecurityPolicy::default();
    let header = policy.to_header_value(None);
    assert!(header.contains("default-src"));
    assert!(header.contains("script-src"));
    assert!(header.contains("style-src"));
    assert!(header.contains("img-src"));
}

#[test]
fn test_to_header_value_with_nonce() {
    let policy = SecurityPolicy::default();
    let header = policy.to_header_value(Some("abc123"));
    assert!(header.contains("'nonce-abc123'"));
}

#[test]
fn test_to_header_value_contains_all_directives() {
    let policy = SecurityPolicy::default();
    let header = policy.to_header_value(None);
    assert!(header.contains("font-src"));
    assert!(header.contains("connect-src"));
    assert!(header.contains("frame-ancestors"));
    assert!(header.contains("base-uri"));
    assert!(header.contains("form-action"));
}

#[test]
fn test_to_header_value_removes_unsafe_inline_with_nonce() {
    let policy = SecurityPolicy::default();
    let header = policy.to_header_value(Some("mynonce"));
    // Le nonce est injecté dans script-src et 'unsafe-inline' y est retiré.
    // style-src conserve 'unsafe-inline' intentionnellement (htmx, default()).
    assert!(header.contains("'nonce-mynonce'"));
    let script_src = header
        .split(';')
        .find(|d| d.trim_start().starts_with("script-src"))
        .unwrap_or("");
    assert!(!script_src.contains("'unsafe-inline'"));
}

#[test]
fn test_strict_no_unsafe_inline_in_script() {
    let policy = SecurityPolicy::strict();
    let header = policy.to_header_value(Some("nonce_strict"));
    assert!(!header.contains("'unsafe-inline'"));
    assert!(header.contains("'nonce-nonce_strict'"));
}

#[test]
fn test_permissive_frame_ancestors_self() {
    let policy = SecurityPolicy::permissive();
    assert_eq!(policy.frame_ancestors, vec!["'self'".to_string()]);
    let header = policy.to_header_value(None);
    assert!(header.contains("frame-ancestors 'self'"));
}

#[test]
fn test_csp_config_custom_default_src() {
    let csp = CspConfig::default().default_src(vec!["'self'", "cdn.example.com"]);
    assert!(
        csp.get_policy()
            .default_src
            .contains(&"cdn.example.com".to_string())
    );
}

#[test]
fn test_csp_config_custom_scripts() {
    let csp = CspConfig::default().scripts(vec!["'self'", "cdn.js.com"]);
    assert!(
        csp.get_policy()
            .script_src
            .contains(&"cdn.js.com".to_string())
    );
}

#[test]
fn test_csp_config_upgrade_insecure() {
    let csp = CspConfig::default().with_upgrade_insecure(true);
    assert!(csp.get_policy().upgrade_insecure_requests);
}

#[test]
fn test_csp_config_preset_strict() {
    let csp = CspConfig::default().policy(SecurityPolicy::strict());
    assert!(csp.get_policy().upgrade_insecure_requests);
}

// ── CspConfig — builder methods manquants ───────────────────────

#[test]
fn test_csp_config_styles() {
    let csp = CspConfig::default().styles(vec!["'self'", "cdn.example.com"]);
    assert!(
        csp.get_policy()
            .style_src
            .contains(&"cdn.example.com".to_string())
    );
}

#[test]
fn test_csp_config_images() {
    let csp = CspConfig::default().images(vec!["'self'", "data:"]);
    assert!(csp.get_policy().img_src.contains(&"data:".to_string()));
}

#[test]
fn test_csp_config_fonts() {
    let csp = CspConfig::default().fonts(vec!["'self'", "https://fonts.gstatic.com"]);
    assert!(
        csp.get_policy()
            .font_src
            .contains(&"https://fonts.gstatic.com".to_string())
    );
}

#[test]
fn test_csp_config_connect() {
    let csp = CspConfig::default().connect(vec!["'self'", "https://api.example.com"]);
    assert!(
        csp.get_policy()
            .connect_src
            .contains(&"https://api.example.com".to_string())
    );
}

#[test]
fn test_csp_config_objects() {
    let csp = CspConfig::default().objects(vec!["'none'"]);
    assert!(csp.get_policy().object_src.contains(&"'none'".to_string()));
    // `'none'` is already the default: a value the default doesn't hold proves the call.
    let csp = CspConfig::default().objects(vec!["https://cdn.example.com"]);
    assert_eq!(
        csp.get_policy().object_src,
        vec!["https://cdn.example.com".to_string()]
    );
}

#[test]
fn test_csp_config_media() {
    let csp = CspConfig::default().media(vec!["'self'", "https://media.example.com"]);
    assert!(
        csp.get_policy()
            .media_src
            .contains(&"https://media.example.com".to_string())
    );
}

#[test]
fn test_csp_config_frames() {
    let csp = CspConfig::default().frames(vec!["'self'"]);
    assert!(csp.get_policy().frame_src.contains(&"'self'".to_string()));
}

#[test]
fn test_csp_config_frame_ancestors_none() {
    let csp = CspConfig::default().frame_ancestors(vec!["'none'"]);
    assert!(
        csp.get_policy()
            .frame_ancestors
            .contains(&"'none'".to_string())
    );
}

#[test]
fn test_csp_config_base_uri() {
    let csp = CspConfig::default().base_uri(vec!["'self'"]);
    assert!(csp.get_policy().base_uri.contains(&"'self'".to_string()));
}

#[test]
fn test_csp_config_form_action() {
    let csp = CspConfig::default().form_action(vec!["'self'", "https://form.example.com"]);
    assert!(
        csp.get_policy()
            .form_action
            .contains(&"https://form.example.com".to_string())
    );
}

#[test]
fn test_csp_config_preset_permissive() {
    let csp = CspConfig::default().policy(SecurityPolicy::permissive());
    assert!(
        csp.get_policy()
            .script_src
            .contains(&"'unsafe-eval'".to_string())
    );
}

// ── to_header_value — branches restantes ─────────────────────────────────────

#[test]
fn test_to_header_value_upgrade_insecure() {
    let policy = SecurityPolicy::strict(); // upgrade_insecure_requests = true
    let header = policy.to_header_value(None);
    assert!(header.contains("upgrade-insecure-requests"));
}

#[test]
fn test_to_header_value_nonce_vide_pas_injecte() {
    let policy = SecurityPolicy::default();
    let header = policy.to_header_value(Some(""));
    // Nonce vide → filtré → pas injecté
    assert!(!header.contains("'nonce-'"));
}

#[test]
fn test_to_header_value_object_media_frame_src() {
    let policy = SecurityPolicy::default();
    let header = policy.to_header_value(None);
    assert!(header.contains("object-src"));
    assert!(header.contains("media-src"));
    assert!(header.contains("frame-src"));
}

// ── Middlewares HTTP ──────────────────────────────────────────────────────────

fn security_headers_app(engine: AEngine) -> Router {
    Router::new()
        .route("/", get(|| async { "ok" }))
        .layer(middleware::from_fn_with_state(
            engine,
            security_headers_middleware,
        ))
}

fn https_redirect_app(engine: AEngine) -> Router {
    Router::new()
        .route("/path", get(|| async { "ok" }))
        .layer(middleware::from_fn_with_state(
            engine,
            https_redirect_middleware,
        ))
}

#[tokio::test]
async fn test_security_headers_middleware_ajoute_csp_et_autres() {
    let engine = build_engine_https().await;
    let resp = request::get(security_headers_app(engine), "/").await;
    assert_status(&resp, 200);
    assert_has_header(&resp, "content-security-policy");
    assert_has_header(&resp, "x-content-type-options");
    assert_has_header(&resp, "x-frame-options");
    assert_has_header(&resp, "strict-transport-security");
    assert_has_header(&resp, "referrer-policy");
}

#[tokio::test]
async fn test_security_headers_middleware_nonce_injecte_dans_csp() {
    let engine = build_engine().await;
    let resp = request::get(security_headers_app(engine), "/").await;
    let csp = resp
        .headers()
        .get("content-security-policy")
        .unwrap()
        .to_str()
        .unwrap();
    // security_headers_middleware generates and injects a nonce unconditionally.
    assert!(csp.contains("nonce-"));
}

#[tokio::test]
async fn test_security_headers_middleware_x_frame_options_deny() {
    let engine = build_engine().await;
    let resp = request::get(security_headers_app(engine), "/").await;
    assert_header_eq(&resp, "x-frame-options", "DENY");
}

#[tokio::test]
async fn test_security_headers_middleware_hsts_present() {
    let engine = build_engine_https().await;
    let resp = request::get(security_headers_app(engine), "/").await;
    let hsts = resp
        .headers()
        .get("strict-transport-security")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(hsts.contains("max-age=31536000"));
}

/// `GET /path?x=1` with `Host: example.com` and the given `X-Forwarded-Proto`.
async fn https_redirect_get(
    engine: AEngine,
    forwarded_proto: Option<&str>,
) -> axum::response::Response {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;
    let mut req = Request::builder()
        .uri("/path?x=1")
        .header("host", "example.com");
    if let Some(proto) = forwarded_proto {
        req = req.header("x-forwarded-proto", proto);
    }
    https_redirect_app(engine)
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn test_https_redirect_disabled_par_defaut() {
    // enforce_https = false par défaut → pas de redirection, même en HTTP
    let resp = https_redirect_get(build_engine().await, Some("http")).await;
    assert_status(&resp, 200);
}

#[tokio::test]
async fn test_https_redirect_redirige_ce_que_le_proxy_a_recu_en_http() {
    let resp = https_redirect_get(build_engine_https().await, Some("http")).await;
    assert_eq!(resp.status().as_u16(), 308);
    assert_eq!(
        resp.headers().get("location").unwrap(),
        "https://example.com/path?x=1",
        "même hôte, même chemin, même query"
    );
}

#[tokio::test]
async fn test_https_redirect_passe_si_deja_https() {
    let resp = https_redirect_get(build_engine_https().await, Some("https")).await;
    assert_status(&resp, 200);
}

// Sans l'en-tête, rien ne distingue une requête HTTP d'une requête qu'un proxy
// a reçue en HTTPS sans le dire : la rediriger bouclerait à l'infini.
#[tokio::test]
async fn test_https_redirect_sans_en_tete_ne_redirige_pas() {
    let resp = https_redirect_get(build_engine_https().await, None).await;
    assert_status(&resp, 200);
}

// Plusieurs proxys : la première valeur est celle vue par le client.
#[tokio::test]
async fn test_https_redirect_lit_la_premiere_valeur() {
    let engine = build_engine_https().await;
    let resp = https_redirect_get(engine.clone(), Some("http, https")).await;
    assert_eq!(resp.status().as_u16(), 308);
    let resp = https_redirect_get(engine, Some("https, http")).await;
    assert_status(&resp, 200);
}

// Written from cargo-mutants survivors (2026-10-07).
#[test]
fn test_nonce_strips_unsafe_inline_and_unsafe_hashes() {
    use runique::middleware::security::csp::SecurityPolicy;
    let policy = SecurityPolicy {
        script_src: vec!["'self'".into(), "'unsafe-inline'".into()],
        style_src: vec![
            "'self'".into(),
            "'unsafe-inline'".into(),
            "'unsafe-hashes'".into(),
        ],
        ..SecurityPolicy::default()
    };
    let with_nonce = policy.to_header_value(Some("abc"));
    assert!(!with_nonce.contains("'unsafe-inline'"), "{with_nonce}");
    assert!(!with_nonce.contains("'unsafe-hashes'"), "{with_nonce}");
    assert!(
        with_nonce.contains("script-src 'self' 'nonce-abc'"),
        "{with_nonce}"
    );
    assert!(
        with_nonce.contains("style-src 'self' 'nonce-abc'"),
        "{with_nonce}"
    );
    // Without a nonce, the policy is left as written.
    let without = policy.to_header_value(None);
    assert!(without.contains("'unsafe-inline'") && without.contains("'unsafe-hashes'"));
}

#[test]
fn test_merge_htmx_hashes_adds_each_hash_once() {
    use runique::middleware::security::csp::SecurityPolicy;
    let mut policy = SecurityPolicy::default();
    let before = policy.style_src.len();
    policy.merge_htmx_hashes();
    let after_one = policy.style_src.len();
    assert!(after_one > before, "hashes added");
    policy.merge_htmx_hashes();
    assert_eq!(policy.style_src.len(), after_one, "no duplicate");
}

/// The policy a project writes in its own file, on top of the default one.
fn project_policy(csp: CspConfig) -> CspConfig {
    csp.report_only(true)
        .with_images(|i| i.data(true).https(true))
        .with_fonts(|f| f.data(true).from("https://fonts.gstatic.com"))
        .with_styles(|s| s.from("https://fonts.googleapis.com"))
        .with_frames(|f| f.same_site(true))
}

#[test]
fn test_a_policy_turned_on_item_by_item_keeps_what_it_does_not_name() {
    let csp = project_policy(CspConfig::default());
    assert!(csp.get_policy().report_only);
    assert_eq!(
        csp.get_policy().to_header_value(Some("abc")),
        "default-src 'none'; script-src 'self' 'nonce-abc'; \
         style-src 'self' https://fonts.googleapis.com 'nonce-abc'; \
         img-src 'self' data: https:; font-src 'self' data: https://fonts.gstatic.com; \
         connect-src 'self'; object-src 'none'; media-src 'self'; frame-src 'self'; \
         frame-ancestors 'none'; base-uri 'self'; form-action 'self'"
    );
}

/// Each `with_*` method changes its own directive and no other.
#[test]
fn test_each_theme_changes_its_own_directive() {
    type Theme = fn(CspConfig) -> CspConfig;
    const SITE: &str = "https://only.example.com";
    let themes: [(&str, Theme); 14] = [
        ("default-src", |c| c.with_default_src(|s| s.from(SITE))),
        ("script-src", |c| c.with_scripts(|s| s.from(SITE))),
        ("style-src", |c| c.with_styles(|s| s.from(SITE))),
        ("img-src", |c| c.with_images(|s| s.from(SITE))),
        ("font-src", |c| c.with_fonts(|s| s.from(SITE))),
        ("connect-src", |c| c.with_connect(|s| s.from(SITE))),
        ("media-src", |c| c.with_media(|s| s.from(SITE))),
        ("frame-src", |c| c.with_frames(|s| s.from(SITE))),
        ("frame-ancestors", |c| {
            c.with_frame_ancestors(|s| s.from(SITE))
        }),
        ("object-src", |c| c.with_objects(|s| s.from(SITE))),
        ("worker-src", |c| c.with_workers(|s| s.from(SITE))),
        ("manifest-src", |c| c.with_manifest(|s| s.from(SITE))),
        ("base-uri", |c| c.with_base_uri(|s| s.from(SITE))),
        ("form-action", |c| c.with_form_action(|s| s.from(SITE))),
    ];
    for (directive, theme) in themes {
        let header = theme(CspConfig::default())
            .get_policy()
            .to_header_value(None);
        let changed: Vec<&str> = header.split("; ").filter(|d| d.contains(SITE)).collect();
        assert_eq!(changed.len(), 1, "{directive}: {header}");
        assert!(changed[0].starts_with(&format!("{directive} ")), "{header}");
    }
}

/// The presets are untouched, and serve as a start for the themes.
#[test]
fn test_the_presets_stay_as_they_were() {
    assert_eq!(
        SecurityPolicy::strict().to_header_value(None),
        "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; \
         font-src 'self'; connect-src 'self'; object-src 'none'; media-src 'self'; \
         frame-src 'none'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'; \
         upgrade-insecure-requests"
    );
    assert_eq!(
        SecurityPolicy::permissive().to_header_value(None),
        "default-src 'none'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; \
         style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self' data:; \
         connect-src 'self'; object-src 'self'; media-src 'self' https:; frame-src 'self'; \
         frame-ancestors 'self'; base-uri 'self'; form-action 'self'"
    );
    let strict = CspConfig::default()
        .policy(SecurityPolicy::strict())
        .with_images(|i| i.data(true));
    assert_eq!(strict.get_policy().img_src, ["'self'", "data:"]);
    assert!(strict.get_policy().upgrade_insecure_requests);
}
