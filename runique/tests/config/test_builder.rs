//! Tests — app/builder.rs + errors/build.rs + app/staging/*.rs
//!
//! Couvre :
//! - BuildError / BuildFailure / CheckError / CheckReport
//! - StaticStaging
//! - CoreStaging (sans et avec DB)
//! - MiddlewareStaging builder methods
//! - MiddlewareConfig (development / production)
//! - AdminStaging (new, enable/disable, validate, is_ready, routes…)
//! - RuniqueAppBuilder (construction, méthodes chainables, build())

use axum::{Router, routing::get};
#[cfg(feature = "admin")]
use runique::admin::AdminConfig;
#[cfg(feature = "admin")]
use runique::app::staging::AdminStaging;
use runique::{
    app::{
        BuildError, BuildFailure, CheckError, CheckReport, RuniqueAppBuilder,
        staging::{CoreStaging, MiddlewareStaging, StaticStaging},
    },
    config::app::RuniqueConfig,
    middleware::{MiddlewareConfig, PermissionsPolicyConfig},
    translation::{Lang, with_lang},
};
use serial_test::serial;
use tower_sessions::cookie::time::Duration;

// `#[serial]` sur les tests `build()` : `RuniqueAppBuilder::build()` draine
// inconditionnellement le registre global `PENDING_URLS` (partagé avec toutes
// les autres suites `#[serial]` qui construisent une app). Un build concurrent
// non serialisé peut voler les routes nommées d'un autre build en cours. Voir
// `register_url.rs` et le commentaire identique dans `test_admin_password_security.rs`.

/// The text of `err` in English. Other tests set the language of the whole
/// process for a moment (`set_lang`), and a text read then is in theirs.
async fn in_english(err: &BuildError) -> String {
    with_lang(Lang::En, async { err.to_string() }).await
}

// ─── Mock AdminAuth pour les tests ────────────────────────────────────────────

// ════════════════════════════════════════════════════════════════
// CheckError
// ════════════════════════════════════════════════════════════════

#[test]
fn test_check_error_new_champs() {
    let err = CheckError::new("Database", "Connexion manquante");
    assert_eq!(err.component, "Database");
    assert_eq!(err.message, "Connexion manquante");
    assert!(err.suggestion.is_none());
}

#[test]
fn test_check_error_with_suggestion() {
    let err = CheckError::new("Database", "Manquante").with_suggestion("Ajoutez .with_database()");
    assert_eq!(err.suggestion, Some("Ajoutez .with_database()".to_string()));
}

#[test]
fn test_check_error_display_sans_suggestion() {
    let err = CheckError::new("Session", "Store manquant");
    let s = format!("{}", err);
    assert!(s.contains("Session"));
    assert!(s.contains("Store manquant"));
}

#[test]
fn test_check_error_display_avec_suggestion() {
    let err = CheckError::new("DB", "Absent").with_suggestion("Utilisez .with_database()");
    let s = format!("{}", err);
    assert!(s.contains("Suggestion"));
    assert!(s.contains("with_database"));
}

#[test]
fn test_check_error_debug() {
    let err = CheckError::new("X", "Y");
    assert!(format!("{:?}", err).contains("CheckError"));
}

// ════════════════════════════════════════════════════════════════
// CheckReport
// ════════════════════════════════════════════════════════════════

#[test]
fn test_check_report_new_vide() {
    let report = CheckReport::new();
    assert!(!report.has_errors());
    assert_eq!(report.count(), 0);
    assert!(report.errors.is_empty());
}

#[test]
fn test_check_report_default_vide() {
    let report = CheckReport::default();
    assert!(!report.has_errors());
}

#[test]
fn test_check_report_add_une_erreur() {
    let mut report = CheckReport::new();
    report.add(CheckError::new("DB", "Manquante"));
    assert!(report.has_errors());
    assert_eq!(report.count(), 1);
}

#[test]
fn test_check_report_add_plusieurs_erreurs() {
    let mut report = CheckReport::new();
    report.add(CheckError::new("DB", "Manquante"));
    report.add(CheckError::new("Templates", "Absents"));
    assert_eq!(report.count(), 2);
}

#[test]
fn test_check_report_debug() {
    let report = CheckReport::new();
    assert!(format!("{:?}", report).contains("CheckReport"));
}

// ════════════════════════════════════════════════════════════════
// BuildError
// ════════════════════════════════════════════════════════════════

#[test]
fn test_build_error_validation() {
    let err = BuildError::validation("Config invalide");
    assert!(matches!(err.failure, BuildFailure::ValidationFailed(_)));
    assert!(err.context.is_none());
}

#[tokio::test]
async fn test_build_error_validation_display() {
    let err = BuildError::validation("Config invalide");
    let s = in_english(&err).await;
    assert!(s.contains("Build validation failed"));
    assert!(s.contains("Config invalide"));
}

#[test]
fn test_build_error_template() {
    let err = BuildError::template("Template introuvable");
    assert!(matches!(err.failure, BuildFailure::TemplateLoadFailed(_)));
}

#[tokio::test]
async fn test_build_error_template_display() {
    let err = BuildError::template("Erreur tera");
    let s = in_english(&err).await;
    assert!(s.contains("Template loading failed"));
    assert!(s.contains("Erreur tera"));
}

#[test]
fn test_build_error_database_missing() {
    let err = BuildError::database_missing();
    assert!(matches!(err.failure, BuildFailure::DatabaseMissing));
}

#[tokio::test]
async fn test_build_error_database_missing_display() {
    let err = BuildError::database_missing();
    let s = in_english(&err).await;
    assert!(s.contains("Database") || s.contains("database"));
}

#[test]
fn test_build_error_check() {
    let mut report = CheckReport::new();
    report.add(CheckError::new("DB", "Absente"));
    let err = BuildError::check(report);
    assert!(matches!(err.failure, BuildFailure::CheckFailed(_)));
}

#[test]
fn test_build_error_check_display_avec_erreurs() {
    let mut report = CheckReport::new();
    report.add(
        CheckError::new("Database", "Connexion manquante")
            .with_suggestion("Ajoutez .with_database()"),
    );
    let err = BuildError::check(report);
    let s = format!("{}", err);
    assert!(s.contains("check error") || s.contains("1"));
    assert!(s.contains("Database"));
}

#[test]
fn test_build_error_with_context() {
    let err = BuildError::validation("Erreur").with_context("Contexte additionnel");
    assert_eq!(err.context, Some("Contexte additionnel".to_string()));
}

#[tokio::test]
async fn test_build_error_with_context_display() {
    let err = BuildError::validation("Test").with_context("Mon contexte");
    let s = in_english(&err).await;
    assert!(s.contains("Context: Mon contexte"));
}

// Written from cargo-mutants survivors (2026-12-02): one error per line, with
// its suggestion under it, and no line after the last.
#[tokio::test]
async fn a_report_lists_each_error_on_its_own_line() {
    let mut report = CheckReport::new();
    report.add(
        CheckError::new("Database", "Connexion manquante")
            .with_suggestion("Ajoutez .with_database()"),
    );
    report.add(CheckError::new("Templates", "Dossier introuvable"));
    assert_eq!(
        in_english(&BuildError::check(report)).await,
        "Build failed with 2 check error(s)\n\n  \
         1. Database - Connexion manquante\n     \
         → Ajoutez .with_database()\n  \
         2. Templates - Dossier introuvable"
    );
}

#[test]
fn test_build_error_from_tera_error() {
    let tera_err = tera::Error::message("Template manquant");
    let build_err: BuildError = tera_err.into();
    assert!(matches!(
        build_err.failure,
        BuildFailure::TemplateLoadFailed(_)
    ));
}

#[test]
fn test_build_error_debug() {
    let err = BuildError::validation("X");
    assert!(format!("{:?}", err).contains("BuildError"));
}

#[test]
fn test_build_error_est_error_trait() {
    let err = BuildError::validation("test");
    let _: &dyn std::error::Error = &err;
}

// ════════════════════════════════════════════════════════════════
// StaticStaging
// ════════════════════════════════════════════════════════════════

#[test]
fn test_static_staging_validate_ok() {
    let s = StaticStaging::new();
    assert!(s.validate().is_ok());
}

#[test]
fn test_static_staging_validate_disabled_ok() {
    let s = StaticStaging::new().enabled(false);
    assert!(s.validate().is_ok());
}

#[test]
fn test_static_staging_is_ready_toujours_true() {
    assert!(StaticStaging::new().is_ready());
    assert!(StaticStaging::new().enabled(false).is_ready());
}

// ════════════════════════════════════════════════════════════════
// CoreStaging
// ════════════════════════════════════════════════════════════════

#[test]
fn test_core_staging_new_sans_db() {
    let core = CoreStaging::new();
    assert!(!core.is_ready()); // ORM activé → false sans DB
}

#[test]
fn test_core_staging_default() {
    let core = CoreStaging::default();
    assert!(!core.is_ready());
}

#[test]
fn test_core_staging_validate_sans_db_retourne_err() {
    let core = CoreStaging::new();
    let result = core.validate();
    assert!(result.is_err());
    if let Err(build_err) = result {
        if let BuildFailure::CheckFailed(report) = &build_err.failure {
            assert!(report.has_errors());
            assert!(
                report
                    .errors
                    .iter()
                    .any(|e| e.component.contains("Database"))
            );
        } else {
            panic!("Attendu CheckFailed, obtenu {:?}", build_err.failure);
        }
    }
}

#[tokio::test]
async fn test_core_staging_with_database_is_ready() {
    use sea_orm::Database;
    let db = Database::connect("sqlite::memory:").await.unwrap();
    let core = CoreStaging::new().with_database(db);
    assert!(core.is_ready());
    assert!(core.validate().is_ok());
}

// ════════════════════════════════════════════════════════════════
// MiddlewareConfig (development / production profiles)
// ════════════════════════════════════════════════════════════════

#[test]
fn test_middleware_config_development() {
    let config = MiddlewareConfig::development();
    assert!(!config.enable_host_validation);
    assert!(config.enable_debug_errors);
    assert!(!config.enable_cache);
}

#[test]
fn test_middleware_config_production() {
    let config = MiddlewareConfig::production();
    assert!(config.enable_host_validation);
    assert!(config.enable_debug_errors);
    assert!(config.enable_cache);
}

// ════════════════════════════════════════════════════════════════
// MiddlewareStaging — API publique (champs internes = pub(crate))
// ════════════════════════════════════════════════════════════════

#[test]
fn test_middleware_staging_new_debug_profil_dev() {
    let ms = MiddlewareStaging::new(true);
    assert!(!ms.features().enable_host_validation);
    assert!(ms.features().enable_debug_errors);
    assert!(!ms.features().enable_cache);
}

#[test]
fn test_middleware_staging_new_prod_profil_prod() {
    let ms = MiddlewareStaging::new(false);
    assert!(ms.features().enable_host_validation);
    assert!(ms.features().enable_debug_errors);
    assert!(ms.features().enable_cache);
}

#[test]
fn test_middleware_staging_with_allowed_hosts_enabled() {
    let ms = MiddlewareStaging::new(true)
        .with_allowed_hosts(|h| h.enabled(true).host("monsite.fr").host("www.monsite.fr"));
    assert!(ms.features().enable_host_validation);
    assert_eq!(ms.allowed_hosts().len(), 2);
}

#[test]
fn test_middleware_staging_with_allowed_hosts_disabled() {
    let ms =
        MiddlewareStaging::new(true).with_allowed_hosts(|h| h.enabled(false).host("monsite.fr"));
    assert!(!ms.features().enable_host_validation);
}

#[test]
fn test_middleware_staging_host_config_hosts_batch() {
    let ms = MiddlewareStaging::new(true)
        .with_allowed_hosts(|h| h.enabled(true).hosts(vec!["a.fr", "b.fr", "c.fr"]));
    assert_eq!(ms.allowed_hosts().len(), 3);
}

#[test]
fn test_middleware_staging_no_allowed_hosts_disabled_by_default() {
    let ms = MiddlewareStaging::new(true);
    assert!(!ms.features().enable_host_validation);
    assert!(ms.allowed_hosts().is_empty());
}

#[test]
fn test_middleware_staging_allowed_hosts_defaut_suit_le_mode() {
    let prod = MiddlewareStaging::new(false).with_allowed_hosts(|h| h.host("monsite.fr"));
    assert!(prod.features().enable_host_validation, "prod + hôtes");
    assert_eq!(prod.allowed_hosts().len(), 1);

    let dev = MiddlewareStaging::new(true).with_allowed_hosts(|h| h.host("monsite.fr"));
    assert!(!dev.features().enable_host_validation, "dev + hôtes");
    assert_eq!(dev.allowed_hosts().len(), 1, "la liste est gardée en dev");
}

#[test]
fn test_middleware_staging_allowed_hosts_liste_vide_ne_valide_pas_par_defaut() {
    for dev in [false, true] {
        let ms = MiddlewareStaging::new(dev).with_allowed_hosts(|h| h);
        assert!(!ms.features().enable_host_validation, "dev: {dev}");
        assert!(ms.allowed_hosts().is_empty());
    }
}

#[test]
fn test_middleware_staging_allowed_hosts_enabled_a_le_dernier_mot() {
    let dev_on = MiddlewareStaging::new(true).with_allowed_hosts(|h| h.enabled(true).host("a.fr"));
    assert!(
        dev_on.features().enable_host_validation,
        "enabled(true) en dev"
    );

    let prod_off =
        MiddlewareStaging::new(false).with_allowed_hosts(|h| h.enabled(false).host("a.fr"));
    assert!(
        !prod_off.features().enable_host_validation,
        "enabled(false) en prod"
    );

    for dev in [false, true] {
        let ms = MiddlewareStaging::new(dev).with_allowed_hosts(|h| h.enabled(true));
        assert!(
            ms.features().enable_host_validation,
            "liste vide, dev: {dev}"
        );
    }
    let ms = MiddlewareStaging::new(false).with_allowed_hosts(|h| h.host("a.fr").enabled(false));
    assert!(
        !ms.features().enable_host_validation,
        "l'ordre des appels ne change rien"
    );
}

#[test]
fn test_middleware_staging_from_config_allowed_hosts_suit_config_dev() {
    for (dev, attendu) in [(false, true), (true, false)] {
        let config = RuniqueConfig {
            dev,
            ..RuniqueConfig::default()
        };
        let sans = MiddlewareStaging::from_config(&config);
        assert!(!sans.features().enable_host_validation, "dev: {dev}");

        let avec = MiddlewareStaging::from_config(&config).with_allowed_hosts(|h| h.host("a.fr"));
        assert_eq!(
            avec.features().enable_host_validation,
            attendu,
            "dev: {dev}"
        );
    }
}

#[test]
fn test_middleware_staging_with_debug_errors_false() {
    let ms = MiddlewareStaging::new(false).with_debug_errors(false);
    assert!(!ms.features().enable_debug_errors);
}

#[test]
fn test_middleware_staging_with_debug_errors_true() {
    let ms = MiddlewareStaging::new(false).with_debug_errors(true);
    assert!(ms.features().enable_debug_errors);
}

#[test]
fn test_middleware_staging_with_cache_true() {
    let ms = MiddlewareStaging::new(true).with_cache(true);
    assert!(ms.features().enable_cache);
}

#[test]
fn test_middleware_staging_with_cache_false() {
    let ms = MiddlewareStaging::new(false).with_cache(false);
    assert!(!ms.features().enable_cache);
}

#[test]
fn test_middleware_staging_with_session_duration() {
    let ms = MiddlewareStaging::new(true).with_session_duration(Duration::hours(2));
    assert_eq!(ms.session_duration(), Duration::hours(2));
}

#[test]
fn test_middleware_staging_session_duration_defaut_24h() {
    let ms = MiddlewareStaging::new(true);
    assert_eq!(ms.session_duration(), Duration::seconds(86400));
}

#[test]
fn test_middleware_staging_validate_ok() {
    let ms = MiddlewareStaging::new(true);
    assert!(ms.validate().is_ok());
}

#[test]
fn test_middleware_staging_validate_prod_ok() {
    let ms = MiddlewareStaging::new(false);
    assert!(ms.validate().is_ok());
}

#[test]
fn test_middleware_staging_is_ready_toujours_true() {
    assert!(MiddlewareStaging::new(true).is_ready());
    assert!(MiddlewareStaging::new(false).is_ready());
}

// ════════════════════════════════════════════════════════════════
// CorsConfig — via MiddlewareStaging::validate() (mêmes champs pub(crate) que
// l'applicator, pas d'accesseur dédié — la validation EST le comportement
// de sécurité qui compte : wildcard + credentials = fuite de cookies cross-origin).
// ════════════════════════════════════════════════════════════════

#[test]
fn test_cors_wildcard_with_credentials_fails_validation() {
    let ms = MiddlewareStaging::new(true).with_cors(|c| c.any_origin().allow_credentials(true));
    let err = ms
        .validate()
        .expect_err("wildcard + credentials doit échouer");
    assert!(matches!(err.failure, BuildFailure::ValidationFailed(_)));
}

#[test]
fn test_cors_wildcard_without_credentials_ok() {
    let ms = MiddlewareStaging::new(true).with_cors(|c| c.any_origin());
    assert!(ms.validate().is_ok());
}

#[test]
fn test_cors_explicit_origin_with_credentials_ok() {
    let ms = MiddlewareStaging::new(true)
        .with_cors(|c| c.origin("https://app.example.com").allow_credentials(true));
    assert!(ms.validate().is_ok());
}

#[test]
fn test_cors_no_config_validates_ok() {
    let ms = MiddlewareStaging::new(true);
    assert!(ms.validate().is_ok());
}

// ════════════════════════════════════════════════════════════════
// PermissionsPolicyConfig
// ════════════════════════════════════════════════════════════════

#[test]
fn test_permissions_policy_config_default_denies_geolocation() {
    let cfg = PermissionsPolicyConfig::default();
    assert!(
        cfg.get_policy()
            .to_header_value()
            .contains("geolocation=()")
    );
}

#[test]
fn test_permissions_policy_config_deny() {
    let cfg = PermissionsPolicyConfig::default().deny("test-feature");
    assert!(
        cfg.get_policy()
            .to_header_value()
            .contains("test-feature=()")
    );
}

#[test]
fn test_permissions_policy_config_allow_self() {
    let cfg = PermissionsPolicyConfig::default().allow_self("test-feature");
    assert!(
        cfg.get_policy()
            .to_header_value()
            .contains("test-feature=(self)")
    );
}

#[test]
fn test_permissions_policy_config_allow_any() {
    let cfg = PermissionsPolicyConfig::default().allow_any("test-feature");
    assert!(
        cfg.get_policy()
            .to_header_value()
            .contains("test-feature=*")
    );
}

#[test]
fn test_permissions_policy_config_allow_list() {
    let cfg = PermissionsPolicyConfig::default().allow("payment", vec!["https://pay.example.com"]);
    assert!(
        cfg.get_policy()
            .to_header_value()
            .contains("payment=(\"https://pay.example.com\")")
    );
}

#[test]
fn test_permissions_policy_config_overwrite_replaces_not_duplicates() {
    // deny() puis allow_self() sur la même feature doit REMPLACER, pas
    // dupliquer la directive (cf. `set()` dans permissions_policy_config.rs).
    let cfg = PermissionsPolicyConfig::default()
        .deny("geolocation")
        .allow_self("geolocation");
    let header = cfg.get_policy().to_header_value();
    assert!(header.contains("geolocation=(self)"));
    assert_eq!(header.matches("geolocation").count(), 1);
}

// ════════════════════════════════════════════════════════════════
// RuniqueAppBuilder — construction et méthodes chainables (sync)
// ════════════════════════════════════════════════════════════════

fn make_config() -> RuniqueConfig {
    let mut config = RuniqueConfig::default();
    // SECRET_KEY ≥ 32 chars : la boot validation (prod) rejette les clés vides/faibles.
    config.server.secret_key = "test_secret_key_at_least_32_characters_long".to_string();
    config
}

#[test]
fn test_builder_new_ne_panique_pas() {
    let _b = RuniqueAppBuilder::new(make_config());
}

#[test]
fn test_builder_routes_chainable() {
    let router = Router::new().route("/", get(|| async { "ok" }));
    let _b = RuniqueAppBuilder::new(make_config()).routes(router);
}

#[test]
fn test_builder_statics_chainable() {
    let _b = RuniqueAppBuilder::new(make_config()).statics();
}

#[test]
fn test_builder_with_session_duration_chainable() {
    let _b = RuniqueAppBuilder::new(make_config()).with_session_duration(Duration::hours(1));
}

#[test]
fn test_builder_middleware_chainable() {
    let _b = RuniqueAppBuilder::new(make_config()).middleware(|m| m.with_csp(|c| c));
}

#[test]
fn test_builder_static_files_chainable() {
    let _b = RuniqueAppBuilder::new(make_config()).static_files(|s| s.enabled(false));
}

#[test]
fn test_builder_core_chainable() {
    let _b = RuniqueAppBuilder::new(make_config()).core(|c| c);
}

#[cfg(feature = "admin")]
#[test]
fn test_builder_with_admin_chainable() {
    let _b = RuniqueAppBuilder::new(make_config()).with_admin(|a| a);
}

#[cfg(feature = "admin")]
#[test]
fn test_builder_chaine_complete_sync() {
    let router = Router::new().route("/", get(|| async { "ok" }));
    let _b = RuniqueAppBuilder::new(make_config())
        .routes(router)
        .with_session_duration(Duration::hours(8))
        .middleware(|m| m.with_debug_errors(false))
        .middleware(|m| m.with_cache(false).with_csp(|c| c))
        .static_files(|s| s.enabled(false))
        .core(|c| c)
        .with_admin(|a| a);
}

// ════════════════════════════════════════════════════════════════
// RuniqueAppBuilder::build() — tests async
// ════════════════════════════════════════════════════════════════

#[tokio::test]
#[serial]
async fn test_build_sans_db_retourne_check_failed() {
    let config = make_config();
    let result = RuniqueAppBuilder::new(config)
        .routes(Router::new())
        .static_files(|s| s.enabled(false))
        .build()
        .await;

    assert!(result.is_err(), "Sans DB, build() doit échouer");
    let err = match result {
        Ok(_) => panic!("Attendu Err, obtenu Ok"),
        Err(e) => e,
    };
    assert!(
        matches!(err.failure, BuildFailure::CheckFailed(_)),
        "Attendu CheckFailed, obtenu {:?}",
        err.failure
    );

    if let BuildFailure::CheckFailed(report) = &err.failure {
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.component.contains("Database")),
            "Le rapport doit mentionner la Database manquante"
        );
    }
}

#[tokio::test]
#[serial]
async fn test_build_avec_database_retourne_ok_ou_template_err() {
    use sea_orm::Database;

    let db = Database::connect("sqlite::memory:").await.unwrap();

    let router = Router::new().route("/", get(|| async { "ok" }));
    let result = RuniqueAppBuilder::new(make_config())
        .routes(router)
        .static_files(|s| s.enabled(false))
        .core(|c| c.with_database(db))
        .build()
        .await;

    // Selon l'environnement de test, le build peut réussir (templates OK)
    // ou échouer sur le chargement des templates Tera (acceptable).
    // Ce qui est inacceptable : CheckFailed (DB manquante) ou panique.
    match result {
        Ok(_app) => {
            // Build complet réussi
        }
        Err(ref e) => {
            assert!(
                !matches!(e.failure, BuildFailure::CheckFailed(_)),
                "Ne doit pas échouer sur CheckFailed avec une DB valide"
            );
            // TemplateLoadFailed ou autre erreur d'environnement = acceptable
        }
    }
}

#[tokio::test]
#[serial]
async fn test_build_check_failed_display_utile() {
    let config = make_config();
    let result = RuniqueAppBuilder::new(config)
        .static_files(|s| s.enabled(false))
        .build()
        .await;

    assert!(result.is_err());
    let err = match result {
        Ok(_) => panic!("Attendu Err"),
        Err(e) => e,
    };
    let msg = format!("{}", err);
    assert!(!msg.is_empty());
}

/// Build avec statics activés → couvre attach_static_files
#[tokio::test]
#[serial]
async fn test_build_avec_statics_couvre_attach_static_files() {
    use sea_orm::Database;
    let db = Database::connect("sqlite::memory:").await.unwrap();

    // RuniqueConfig::default() génère des URLs vides → nest_service("") panique.
    // On configure des valeurs valides pour éviter le panic Axum.
    let mut config = make_config();
    config.static_files.static_url = "/static".to_string();
    config.static_files.media_url = "/media".to_string();
    config.static_files.staticfiles_dirs = ".".to_string();
    config.static_files.media_root = ".".to_string();
    config.static_files.static_runique_url = String::new(); // désactive la 3e route

    let result = RuniqueAppBuilder::new(config)
        .routes(Router::new())
        .statics() // statics enabled → exerce attach_static_files()
        .core(|c| c.with_database(db))
        .build()
        .await;

    match result {
        Ok(_) => {} // succès
        Err(ref e) => {
            assert!(
                !matches!(e.failure, BuildFailure::CheckFailed(_)),
                "Ne doit pas échouer sur CheckFailed avec DB valide"
            );
        }
    }
}

/// Build avec CSP + header_security activés via builder → couvre security_headers_middleware
#[tokio::test]
#[serial]
async fn test_build_profil_production_couvre_csp_host_validation() {
    use sea_orm::Database;
    let db = Database::connect("sqlite::memory:").await.unwrap();

    let mut config = make_config();
    config.dev = false;

    let result = RuniqueAppBuilder::new(config)
        .routes(Router::new())
        .static_files(|s| s.enabled(false))
        .core(|c| c.with_database(db))
        .middleware(|m| m.with_csp(|c| c))
        .build()
        .await;

    match result {
        Ok(_) => {}
        Err(ref e) => {
            assert!(
                !matches!(e.failure, BuildFailure::CheckFailed(_)),
                "Ne doit pas echouer sur CheckFailed avec DB valide"
            );
        }
    }
}

// ════════════════════════════════════════════════════════════════
// AdminStaging
// ════════════════════════════════════════════════════════════════

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_new_disabled_par_defaut() {
    let a = AdminStaging::new();
    assert!(!a.enabled);
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_default_disabled() {
    let a = AdminStaging::default();
    assert!(!a.enabled);
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_enable() {
    let a = AdminStaging::new().enable();
    assert!(a.enabled);
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_disable_apres_enable() {
    let a = AdminStaging::new().enable().disable();
    assert!(!a.enabled);
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_disable_keeps_the_rest_of_the_config() {
    let a = AdminStaging::new()
        .enable()
        .site_title("Back-office")
        .disable();
    assert!(!a.config.enabled);
    assert_eq!(a.config.site_title, "Back-office");
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_with_rate_limiter_is_kept() {
    let a = AdminStaging::new()
        .site_title("Back-office")
        .with_rate_limiter(runique::middleware::security::rate_limit::RateLimiter::new());
    assert!(a.config.rate_limiter.is_some());
    assert_eq!(a.config.site_title, "Back-office");
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_site_title() {
    let a = AdminStaging::new().site_title("Mon Admin");
    assert_eq!(a.config.site_title, "Mon Admin");
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_path_stocke_le_chemin() {
    let a = AdminStaging::new().path("/admin");
    assert_eq!(a.config.prefix, "/admin");
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_is_ready_disabled() {
    assert!(AdminStaging::new().is_ready()); // disabled → toujours prêt
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_is_ready_enabled_avec_prefix() {
    let a = AdminStaging::new().enable();
    // prefix par défaut = "/admin" → non vide → is_ready = true
    assert!(a.is_ready());
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_validate_disabled_ok() {
    let a = AdminStaging::new();
    assert!(a.validate().is_ok());
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_staging_validate_enabled_ok() {
    // Accounts come from `eihwaz_users`: nothing else to configure.
    let a = AdminStaging::new().enable();
    assert!(a.validate().is_ok());
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_config_new_prefix_defaut() {
    let c = AdminConfig::new();
    assert_eq!(c.prefix, "/admin");
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_config_site_title() {
    let c = AdminConfig::new().site_title("Runique Admin");
    assert_eq!(c.site_title, "Runique Admin");
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_config_disable() {
    let c = AdminConfig::new().disable();
    assert!(!c.enabled);
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_config_debug() {
    let c = AdminConfig::new();
    assert!(format!("{:?}", c).contains("AdminConfig"));
}

#[cfg(feature = "admin")]
#[test]
fn test_admin_config_clone() {
    let c = AdminConfig::new().site_title("Clone Test");
    let c2 = c.clone();
    assert_eq!(c2.site_title, "Clone Test");
}

// Host validation is configured through the builder only (`.with_allowed_hosts`),
// never switched on by the environment.
#[test]
fn test_middleware_config_from_env_leaves_host_validation_to_the_builder() {
    let config = MiddlewareConfig::from_env();
    assert!(!config.enable_host_validation);
    assert!(config.enable_debug_errors);
}

// Written from cargo-mutants survivors (2026-10-07): each `AdminConfig` setter
// keeps what was set before it (a setter returning `Default` would wipe it).
#[cfg(feature = "admin")]
#[test]
fn test_admin_config_setters_keep_the_rest() {
    let c = AdminConfig::new()
        .site_title("Back-office")
        .prefix("/gestion")
        .reset_password_email_template("emails/reset.html")
        .with_rate_limiter(runique::middleware::security::rate_limit::RateLimiter::new());
    assert_eq!(c.site_title, "Back-office");
    assert_eq!(c.prefix, "/gestion");
    assert_eq!(
        c.reset_password_email_template.as_deref(),
        Some("emails/reset.html")
    );
    assert!(c.rate_limiter.is_some());
}
