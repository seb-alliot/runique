// Tests pour ServerConfig

use runique::config::server::ServerConfig;
use serial_test::serial;

use crate::utils::env::{del_env, set_env};

// ── Valeurs par défaut (sans variables d'environnement) ────────────────────────

#[test]
#[serial]
fn test_server_config_default_ip() {
    del_env("IP_SERVER");
    del_env("PORT");
    del_env("SECRET_KEY");
    let config = ServerConfig::from_env();
    assert_eq!(config.listen.ip_address, "127.0.0.1");
}

#[test]
#[serial]
fn test_server_config_default_port() {
    del_env("PORT");
    let config = ServerConfig::from_env();
    assert_eq!(config.listen.port, 3000);
}

#[test]
#[serial]
fn test_server_config_default_secret_key() {
    del_env("SECRET_KEY");
    let config = ServerConfig::from_env();
    assert_eq!(config.security.secret_key, "default_secret_key");
}

#[test]
#[serial]
fn test_server_config_adresse_construit_correctement() {
    del_env("IP_SERVER");
    del_env("PORT");
    let config = ServerConfig::from_env();
    assert_eq!(config.listen.address(), "127.0.0.1:3000");
}

// ── Lecture depuis variables d'environnement ───────────────────────────────────

#[test]
#[serial]
fn test_server_config_ip_personnalise() {
    set_env("IP_SERVER", "0.0.0.0");
    let config = ServerConfig::from_env();
    assert_eq!(config.listen.ip_address, "0.0.0.0");
    del_env("IP_SERVER");
}

#[test]
#[serial]
fn test_server_config_port_personnalise() {
    set_env("PORT", "8080");
    let config = ServerConfig::from_env();
    assert_eq!(config.listen.port, 8080);
    del_env("PORT");
}

#[test]
#[serial]
fn test_server_config_secret_key_personnalise() {
    set_env("SECRET_KEY", "ma_cle_super_secrete");
    let config = ServerConfig::from_env();
    assert_eq!(config.security.secret_key, "ma_cle_super_secrete");
    del_env("SECRET_KEY");
}

#[test]
#[serial]
fn test_server_config_adresse_avec_ip_et_port_personnalises() {
    set_env("IP_SERVER", "10.0.0.1");
    set_env("PORT", "9000");
    let config = ServerConfig::from_env();
    assert_eq!(config.listen.address(), "10.0.0.1:9000");
    del_env("IP_SERVER");
    del_env("PORT");
}

#[test]
#[serial]
fn test_server_config_port_invalide_utilise_defaut() {
    set_env("PORT", "pas_un_nombre");
    let config = ServerConfig::from_env();
    assert_eq!(config.listen.port, 3000);
    del_env("PORT");
}

// ── Default ────────────────────────────────────────────────────────────────────

/// Une configuration écrite à la main écoute au même endroit qu'un `.env` vide.
#[test]
fn test_server_config_default_trait() {
    let config = ServerConfig::default();
    assert_eq!(config.listen.address(), "127.0.0.1:3000");
    assert!(config.security.secret_key.is_empty());
}

/// L'adresse d'écoute suit le port, même changé après la lecture du `.env`.
#[test]
fn test_server_config_adresse_suit_le_port() {
    let mut config = ServerConfig::default();
    config.listen.port = 8080;
    assert_eq!(config.listen.address(), "127.0.0.1:8080");
}
