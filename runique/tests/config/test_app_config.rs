// Tests pour RuniqueConfig (config agrégée)

use runique::config::app::RuniqueConfig;
use serial_test::serial;

use crate::utils::env::{del_env, set_env};

// ═══════════════════════════════════════════════════════════════
// Default derive
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_runique_config_default_debug_false() {
    let cfg = RuniqueConfig::default();
    assert!(!cfg.debug, "debug doit être false via Default::default()");
}

#[test]
fn test_runique_config_default_base_dir_vide() {
    let cfg = RuniqueConfig::default();
    assert!(cfg.base_dir.is_empty());
}

#[test]
fn test_runique_config_clone() {
    let mut cfg = runique::config::RuniqueConfig {
        debug: true,
        base_dir: "/app".to_string(),
        ..Default::default()
    };
    cfg.debug = true;
    cfg.base_dir = "/app".to_string();
    let cloned = cfg.clone();
    assert_eq!(cloned.debug, cfg.debug);
    assert_eq!(cloned.base_dir, cfg.base_dir);
}

// ═══════════════════════════════════════════════════════════════
// from_env — champs directs
// ═══════════════════════════════════════════════════════════════

#[test]
#[serial]
fn test_runique_config_from_env_base_dir_defaut() {
    del_env("BASE_DIR");
    let cfg = RuniqueConfig::from_env();
    assert_eq!(cfg.base_dir, ".");
}

#[test]
#[serial]
fn test_runique_config_from_env_base_dir_personnalise() {
    set_env("BASE_DIR", "/srv/app");
    let cfg = RuniqueConfig::from_env();
    assert_eq!(cfg.base_dir, "/srv/app");
    del_env("BASE_DIR");
}

#[test]
#[serial]
fn test_runique_config_from_env_debug_true() {
    set_env("DEBUG", "true");
    let cfg = RuniqueConfig::from_env();
    assert!(cfg.debug);
    del_env("DEBUG");
}

#[test]
#[serial]
fn test_runique_config_from_env_debug_false() {
    set_env("DEBUG", "false");
    let cfg = RuniqueConfig::from_env();
    assert!(!cfg.debug);
    del_env("DEBUG");
}

#[test]
#[serial]
fn test_runique_config_from_env_debug_invalide_utilise_assertions() {
    set_env("DEBUG", "pas_un_bool");
    let cfg = RuniqueConfig::from_env();
    // Valeur invalide → false (Production par défaut)
    assert!(!cfg.debug);
    del_env("DEBUG");
}

// ═══════════════════════════════════════════════════════════════
// from_env — RUNIQUE_ENV (mode) indépendant de DEBUG (pages d'erreur)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_runique_config_default_dev_false() {
    assert!(!RuniqueConfig::default().dev);
}

#[test]
#[serial]
fn test_runique_config_from_env_runique_env_dev() {
    for value in ["dev", "DEV", " dev "] {
        set_env("RUNIQUE_ENV", value);
        let cfg = RuniqueConfig::from_env();
        assert!(cfg.dev, "{value:?}");
    }
    del_env("RUNIQUE_ENV");
}

#[test]
#[serial]
fn test_runique_config_from_env_runique_env_prod_absent_ou_inconnu() {
    set_env("RUNIQUE_ENV", "prod");
    assert!(!RuniqueConfig::from_env().dev, "prod");

    del_env("RUNIQUE_ENV");
    assert!(!RuniqueConfig::from_env().dev, "absent");

    for inconnu in ["staging", "development", "true", ""] {
        set_env("RUNIQUE_ENV", inconnu);
        assert!(!RuniqueConfig::from_env().dev, "{inconnu:?}");
    }
    del_env("RUNIQUE_ENV");
}

#[test]
#[serial]
fn test_runique_config_from_env_runique_env_et_debug_independants() {
    for (env, debug) in [
        ("dev", "true"),
        ("dev", "false"),
        ("prod", "true"),
        ("prod", "false"),
    ] {
        set_env("RUNIQUE_ENV", env);
        set_env("DEBUG", debug);
        let cfg = RuniqueConfig::from_env();
        assert_eq!(cfg.dev, env == "dev", "RUNIQUE_ENV={env} DEBUG={debug}");
        assert_eq!(
            cfg.debug,
            debug == "true",
            "RUNIQUE_ENV={env} DEBUG={debug}"
        );
    }
    del_env("RUNIQUE_ENV");
    del_env("DEBUG");
}

#[test]
#[serial]
fn test_runique_config_from_env_cache_suit_runique_env_pas_debug() {
    for (env, debug, cache) in [
        ("dev", "true", false),
        ("dev", "false", false),
        ("prod", "true", true),
        ("prod", "false", true),
    ] {
        set_env("RUNIQUE_ENV", env);
        set_env("DEBUG", debug);
        let cfg = RuniqueConfig::from_env();
        assert_eq!(
            cfg.server.delivery.lets_browser_cache(cfg.dev),
            cache,
            "RUNIQUE_ENV={env} DEBUG={debug}"
        );
    }
    del_env("RUNIQUE_ENV");
    del_env("DEBUG");

    let absent = RuniqueConfig::from_env();
    assert!(
        absent.server.delivery.lets_browser_cache(absent.dev),
        "absent"
    );
}

// ═══════════════════════════════════════════════════════════════
// from_env — sous-configs agrégées
// ═══════════════════════════════════════════════════════════════

#[test]
#[serial]
fn test_runique_config_from_env_contient_server_config() {
    del_env("IP_SERVER");
    del_env("PORT");
    let cfg = RuniqueConfig::from_env();
    // ServerConfig::from_env() donne ip="127.0.0.1" par défaut
    assert_eq!(cfg.server.listen.ip_address, "127.0.0.1");
}

#[test]
#[serial]
fn test_runique_config_from_env_contient_static_config() {
    del_env("STATIC_URL");
    let cfg = RuniqueConfig::from_env();
    assert_eq!(cfg.static_files.static_url, "/static");
}
