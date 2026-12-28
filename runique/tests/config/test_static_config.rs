// Tests pour StaticConfig

use runique::config::static_files::StaticConfig;
use serial_test::serial;

use crate::utils::env::{del_env, restore_media_root, restore_templates_dir, set_env};

// ═══════════════════════════════════════════════════════════════
// Valeurs par défaut (sans variables d'environnement)
// ═══════════════════════════════════════════════════════════════

#[test]
#[serial]
fn test_static_config_default_static_url() {
    del_env("STATIC_URL");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.static_url, "/static");
}

#[test]
#[serial]
fn test_static_config_default_media_url() {
    del_env("MEDIA_URL");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.media_url, "/media");
}

#[test]
#[serial]
fn test_static_config_default_staticfiles_dirs() {
    del_env("STATICFILES_DIRS");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.staticfiles_dirs, "static");
}

#[test]
#[serial]
fn test_static_config_default_media_root() {
    del_env("MEDIA_ROOT");
    del_env("BASE_DIR");
    let cfg = StaticConfig::from_env();
    restore_media_root();
    assert!(
        cfg.media_root.ends_with("/media") || cfg.media_root.ends_with("\\media"),
        "expected media_root to end with /media or \\media, got: {}",
        cfg.media_root
    );
}

#[test]
#[serial]
fn test_static_config_default_staticfiles() {
    del_env("STATICFILES");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.staticfiles, "default_storage");
}

#[test]
#[serial]
fn test_static_config_default_templates_dir() {
    del_env("TEMPLATES_DIR");
    let cfg = StaticConfig::from_env();
    restore_templates_dir();
    assert_eq!(cfg.templates_dir, vec!["templates".to_string()]);
}

#[test]
#[serial]
fn test_static_config_default_static_runique_url() {
    del_env("STATIC_RUNIQUE_URL");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.static_runique_url, "/runique/static");
}

#[test]
#[serial]
fn test_static_config_default_media_runique_url() {
    del_env("MEDIA_RUNIQUE_URL");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.media_runique, "/runique/media");
}

#[test]
#[serial]
fn test_static_config_default_base_dir() {
    del_env("BASE_DIR");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.base_dir, ".");
}

// ═══════════════════════════════════════════════════════════════
// Lecture depuis variables d'environnement
// ═══════════════════════════════════════════════════════════════

#[test]
#[serial]
fn test_static_config_static_url_personnalise() {
    set_env("STATIC_URL", "/assets");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.static_url, "/assets");
    del_env("STATIC_URL");
}

#[test]
#[serial]
fn test_static_config_media_url_personnalise() {
    set_env("MEDIA_URL", "/uploads");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.media_url, "/uploads");
    del_env("MEDIA_URL");
}

#[test]
#[serial]
fn test_static_config_templates_dir_multiples() {
    set_env("TEMPLATES_DIR", "templates/front, templates/admin");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.templates_dir.len(), 2);
    assert_eq!(cfg.templates_dir[0], "templates/front");
    assert_eq!(cfg.templates_dir[1], "templates/admin");
    restore_templates_dir();
}

/// Une virgule de trop ne donne pas de dossier vide : il désignerait le
/// dossier courant (racine du projet, `.env` compris) ou, pour le chargement,
/// la racine du disque.
#[test]
#[serial]
fn test_static_config_templates_dir_ignore_les_elements_vides() {
    set_env("TEMPLATES_DIR", "templates, ,front,");
    let cfg = StaticConfig::from_env();
    restore_templates_dir();
    assert_eq!(cfg.templates_dir, ["templates", "front"]);
}

#[test]
#[serial]
fn test_static_config_templates_dir_vide_ne_donne_aucun_dossier() {
    set_env("TEMPLATES_DIR", "");
    let cfg = StaticConfig::from_env();
    restore_templates_dir();
    assert!(cfg.templates_dir.is_empty(), "{:?}", cfg.templates_dir);
}

#[test]
#[serial]
fn test_static_config_base_dir_personnalise() {
    set_env("BASE_DIR", "/app");
    let cfg = StaticConfig::from_env();
    assert_eq!(cfg.base_dir, "/app");
    del_env("BASE_DIR");
}

// ═══════════════════════════════════════════════════════════════
// Default derive
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_static_config_default_derive_vide() {
    let cfg = StaticConfig::default();
    assert!(cfg.static_url.is_empty());
    assert!(cfg.media_url.is_empty());
    assert!(cfg.templates_dir.is_empty());
    assert!(cfg.base_dir.is_empty());
}
