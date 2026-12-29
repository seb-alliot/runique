// Tests pour csp middleware

use axum::{Router, middleware, routing::get};
use runique::{
    aliases::AEngine,
    config::server::headers::{CspConfig, SecurityPolicy},
    security::{
        headers::security_headers::security_headers_middleware,
        hosts::https_redirect::https_redirect_middleware,
    },
};

use crate::helpers::{
    assert::{assert_has_header, assert_header_eq, assert_status},
    request,
    server::{build_engine, build_engine_https},
};

// ── SecurityPolicy — presets et rendu ───────────────────────────

#[test]
fn test_security_policy_default_is_strict() {
    // Le défaut du framework est le preset strict.
    assert_eq!(
        SecurityPolicy::default().to_header_value(None),
        SecurityPolicy::strict().to_header_value(None)
    );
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
fn test_to_header_value_upgrade_insecure() {
    let policy = SecurityPolicy::strict(); // upgrade_insecure_requests = true
    let header = policy.to_header_value(None);
    assert!(header.contains("upgrade-insecure-requests"));
}

#[test]
fn test_to_header_value_nonce_vide_pas_injecte() {
    let policy = SecurityPolicy::default();
    let header = policy.to_header_value(Some(""));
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

// ── CspConfig — postures et thèmes ───────────────────────────────

#[test]
fn test_csp_default_posture_is_strict() {
    let csp = CspConfig::default();
    assert_eq!(
        csp.get_policy().to_header_value(None),
        SecurityPolicy::strict().to_header_value(None)
    );
}

#[test]
fn test_csp_strict_posture_keeps_upgrade_insecure() {
    let csp = CspConfig::default().strict(|t| t);
    assert!(csp.get_policy().upgrade_insecure_requests);
}

#[test]
fn test_csp_permissive_posture_has_unsafe_eval() {
    let csp = CspConfig::default().permissive(|t| t);
    assert!(
        csp.get_policy()
            .script_src
            .contains(&"'unsafe-eval'".to_string())
    );
}

#[test]
fn test_csp_none_posture_disables_the_header() {
    let csp = CspConfig::default().none();
    assert!(!csp.get_policy().enabled);
}

#[test]
fn test_csp_permissive_can_enable_upgrade_insecure() {
    let csp = CspConfig::default().permissive(|t| t.upgrade_insecure(true));
    assert!(csp.get_policy().upgrade_insecure_requests);
}

#[test]
fn test_csp_scripts_from_host() {
    let csp = CspConfig::default().strict(|t| t.scripts(|s| s.from("cdn.js.com")));
    assert!(
        csp.get_policy()
            .script_src
            .contains(&"cdn.js.com".to_string())
    );
}

#[test]
fn test_csp_styles_from_host() {
    let csp = CspConfig::default().strict(|t| t.styles(|s| s.from("cdn.example.com")));
    assert!(
        csp.get_policy()
            .style_src
            .contains(&"cdn.example.com".to_string())
    );
}

#[test]
fn test_csp_images_data() {
    let csp = CspConfig::default().strict(|t| t.images(|i| i.data(true)));
    assert!(csp.get_policy().img_src.contains(&"data:".to_string()));
}

#[test]
fn test_csp_fonts_from_host() {
    let csp = CspConfig::default().strict(|t| t.fonts(|f| f.from("https://fonts.gstatic.com")));
    assert!(
        csp.get_policy()
            .font_src
            .contains(&"https://fonts.gstatic.com".to_string())
    );
}

#[test]
fn test_csp_connections_from_host() {
    let csp = CspConfig::default().strict(|t| t.connections(|x| x.from("https://api.example.com")));
    assert!(
        csp.get_policy()
            .connect_src
            .contains(&"https://api.example.com".to_string())
    );
}

#[test]
fn test_csp_objects_from_host_drops_none() {
    // `'none'` is the strict default; a named host replaces it.
    let csp = CspConfig::default().strict(|t| t.objects(|o| o.from("https://cdn.example.com")));
    assert_eq!(
        csp.get_policy().object_src,
        vec!["https://cdn.example.com".to_string()]
    );
}

#[test]
fn test_csp_media_from_host() {
    let csp = CspConfig::default().strict(|t| t.media(|m| m.from("https://media.example.com")));
    assert!(
        csp.get_policy()
            .media_src
            .contains(&"https://media.example.com".to_string())
    );
}

#[test]
fn test_csp_framing_embed_allows_self() {
    let csp = CspConfig::default().strict(|t| t.framing(|f| f.embed(true)));
    assert_eq!(csp.get_policy().frame_src, vec!["'self'".to_string()]);
}

#[test]
fn test_csp_framing_default_blocks_ancestors() {
    let csp = CspConfig::default().strict(|t| t);
    assert_eq!(csp.get_policy().frame_ancestors, vec!["'none'".to_string()]);
}

#[test]
fn test_csp_forms_from_host() {
    let csp = CspConfig::default().strict(|t| t.forms(|f| f.from("https://form.example.com")));
    assert!(
        csp.get_policy()
            .form_action
            .contains(&"https://form.example.com".to_string())
    );
}

/// A posture tuned item by item keeps every directive it does not name.
#[test]
fn test_a_posture_tuned_item_by_item_keeps_what_it_does_not_name() {
    let csp = CspConfig::default().strict(|t| {
        t.report_only(true)
            .images(|i| i.data(true).external(true))
            .fonts(|f| f.data(true).from("https://fonts.gstatic.com"))
            .styles(|s| s.from("https://fonts.googleapis.com"))
            .framing(|fr| fr.embed(true))
    });
    assert!(csp.get_policy().report_only);
    assert_eq!(
        csp.get_policy().to_header_value(Some("abc")),
        "default-src 'none'; script-src 'self' 'nonce-abc'; \
         style-src 'self' https://fonts.googleapis.com 'nonce-abc'; \
         img-src 'self' data: https:; font-src 'self' data: https://fonts.gstatic.com; \
         connect-src 'self'; object-src 'none'; media-src 'self'; frame-src 'self'; \
         frame-ancestors 'none'; base-uri 'self'; form-action 'self'; upgrade-insecure-requests"
    );
}

/// Each theme changes its own directive and no other.
#[test]
fn test_each_theme_changes_its_own_directive() {
    type Build = fn(CspConfig) -> String;
    const SITE: &str = "https://only.example.com";
    let themes: [(&str, Build); 9] = [
        ("script-src", |c| {
            c.strict(|t| t.scripts(|s| s.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("style-src", |c| {
            c.strict(|t| t.styles(|s| s.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("img-src", |c| {
            c.strict(|t| t.images(|i| i.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("font-src", |c| {
            c.strict(|t| t.fonts(|f| f.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("connect-src", |c| {
            c.strict(|t| t.connections(|x| x.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("media-src", |c| {
            c.strict(|t| t.media(|m| m.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("form-action", |c| {
            c.strict(|t| t.forms(|f| f.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("object-src", |c| {
            c.strict(|t| t.objects(|o| o.from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
        ("frame-src", |c| {
            c.strict(|t| t.framing(|f| f.embed_from(SITE)))
                .get_policy()
                .to_header_value(None)
        }),
    ];
    for (directive, build) in themes {
        let header = build(CspConfig::default());
        let changed: Vec<&str> = header.split("; ").filter(|d| d.contains(SITE)).collect();
        assert_eq!(changed.len(), 1, "{directive}: {header}");
        assert!(changed[0].starts_with(&format!("{directive} ")), "{header}");
    }
}

/// The presets keep their exact header, serving as the start for the themes.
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
    let strict = CspConfig::default().strict(|t| t.images(|i| i.data(true)));
    assert_eq!(strict.get_policy().img_src, ["'self'", "data:"]);
    assert!(strict.get_policy().upgrade_insecure_requests);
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
    use runique::config::server::headers::SecurityPolicy;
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
    use runique::config::server::headers::SecurityPolicy;
    let mut policy = SecurityPolicy::default();
    let before = policy.style_src.len();
    policy.merge_htmx_hashes();
    let after_one = policy.style_src.len();
    assert!(after_one > before, "hashes added");
    policy.merge_htmx_hashes();
    assert_eq!(policy.style_src.len(), after_one, "no duplicate");
}
