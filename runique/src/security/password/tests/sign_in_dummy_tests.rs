use super::*;
use std::fmt::Debug;

use crate::security::password::{
    config::{External, PasswordHandler},
    hasher::PasswordHasher,
};

#[derive(Debug, Clone)]
struct Tagged;

impl PasswordHasher for Tagged {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(format!("tagged${password}"))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash == format!("tagged${password}")
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("tagged$")
    }
    fn algorithm_name(&self) -> &str {
        "tagged"
    }
}

#[derive(Debug, Clone)]
struct Failing;

impl PasswordHasher for Failing {
    fn hash(&self, _: &str) -> Result<String, String> {
        Err("down".into())
    }
    fn verify(&self, _: &str, _: &str) -> bool {
        false
    }
    fn is_hash(&self, _: &str) -> bool {
        false
    }
    fn algorithm_name(&self) -> &str {
        "failing"
    }
}

#[derive(Clone)]
struct Handler;

impl PasswordHandler for Handler {
    fn name(&self) -> &str {
        "handler"
    }
    fn validate_input(&self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn transform(&self, input: &str) -> Result<String, String> {
        Ok(format!("handled${input}"))
    }
    fn verify(&self, input: &str, stored: &str) -> bool {
        stored == format!("handled${input}")
    }
}

#[test]
fn a_custom_hasher_makes_its_own_dummy_in_auto_and_manual() {
    for config in [
        PasswordConfig::auto_with(Manual::Custom(Box::new(Tagged))),
        PasswordConfig::manual(Manual::Custom(Box::new(Tagged))),
    ] {
        assert_eq!(
            configured_dummy_hash(&config).as_deref(),
            Some("tagged$__runique_dummy__")
        );
    }
}

#[derive(Debug, Clone)]
struct OwnDummy;

impl PasswordHasher for OwnDummy {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(format!("own${password}"))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash == format!("own${password}")
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("own$")
    }
    fn dummy_hash(&self) -> Result<String, String> {
        Ok("own$chosen".into())
    }
    fn algorithm_name(&self) -> &str {
        "own"
    }
}

#[test]
fn a_dummy_chosen_by_the_dev_replaces_the_default_one() {
    assert_eq!(
        configured_dummy_hash(&PasswordConfig::auto_with(Manual::Custom(Box::new(
            OwnDummy
        ))))
        .as_deref(),
        Some("own$chosen")
    );
}

#[test]
fn a_custom_handler_makes_its_own_dummy() {
    assert_eq!(
        configured_dummy_hash(&PasswordConfig::Custom(Box::new(Handler))).as_deref(),
        Some("handled$__runique_dummy__")
    );
}

#[test]
fn a_built_in_algorithm_makes_its_dummy_in_its_own_format() {
    for (config, prefix) in [
        (PasswordConfig::auto(), "$argon2id$"),
        (PasswordConfig::auto_with(Manual::Bcrypt), "$2"),
        (PasswordConfig::manual(Manual::Scrypt), "$scrypt$"),
    ] {
        let dummy = configured_dummy_hash(&config).unwrap();
        assert!(dummy.starts_with(prefix), "{dummy}");
        assert!(!PasswordService::new(config).verify("anything", &dummy));
    }
}

#[test]
fn delegated_keeps_the_argon2_dummy() {
    assert_eq!(
        configured_dummy_hash(&PasswordConfig::Delegated(External::GoogleOAuth)),
        None
    );
}

#[test]
fn a_custom_hasher_that_fails_leaves_the_argon2_dummy() {
    assert_eq!(
        configured_dummy_hash(&PasswordConfig::auto_with(Manual::Custom(Box::new(
            Failing
        )))),
        None
    );
}

#[test]
fn the_sign_in_dummy_follows_the_default_argon2_config() {
    assert!(sign_in_dummy_hash().starts_with("$argon2id$"));
}
