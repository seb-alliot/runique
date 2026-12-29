use super::*;
use std::{fmt::Debug, sync::Arc};

/// A hasher that accepts anything, the empty password included, so a
/// refusal can only come from the service's policy.
#[derive(Debug, Clone)]
struct Echo;

impl PasswordHasher for Echo {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(format!("echo:{password}"))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash == format!("echo:{password}")
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("echo:")
    }
    fn algorithm_name(&self) -> &str {
        "echo"
    }
}

fn auto() -> PasswordService {
    PasswordService::new(PasswordConfig::Auto(AutoConfig {
        algorithm: Manual::Custom(Box::new(Echo)),
        pre_hash_hook: None,
    }))
}

#[test]
fn auto_refuses_an_empty_password_before_the_hasher_and_hashes_the_others() {
    assert!(auto().hash("").is_err());
    assert_eq!(auto().hash("pw").unwrap(), "echo:pw");
}

#[test]
fn every_mode_refuses_an_empty_password_even_with_a_hasher_that_takes_it() {
    let manual = PasswordService::new(PasswordConfig::Manual(Manual::Custom(Box::new(Echo))));
    assert!(manual.hash("").is_err());
    assert_eq!(manual.hash("pw").unwrap(), "echo:pw");
    assert!(
        PasswordService::new(PasswordConfig::auto())
            .hash("")
            .is_err()
    );
}

#[test]
fn the_configured_max_input_len_follows_the_algorithm() {
    assert_eq!(PasswordConfig::auto().max_input_len(), None, "argon2");
    assert_eq!(
        PasswordConfig::auto_with(Manual::Bcrypt).max_input_len(),
        Some(72),
        "bcrypt stops at 72 bytes"
    );
    assert_eq!(
        PasswordConfig::Manual(Manual::Scrypt).max_input_len(),
        None,
        "scrypt"
    );
    assert_eq!(
        PasswordConfig::Manual(Manual::Custom(Box::new(Echo))).max_input_len(),
        None,
        "a custom algorithm imposes no bound unless it declares one"
    );
}

fn with_rule(minimum: usize) -> PasswordService {
    PasswordService::new(PasswordConfig::Auto(AutoConfig {
        algorithm: Manual::Custom(Box::new(Echo)),
        pre_hash_hook: Some(Arc::new(move |p: &str| {
            if p.chars().count() < minimum {
                Err("too short".to_string())
            } else {
                Ok(())
            }
        })),
    }))
}

#[test]
fn a_typed_password_is_judged_by_the_rule_of_the_configuration() {
    let service = with_rule(4);
    assert_eq!(service.check_typed("abc").unwrap_err(), "too short");
    assert!(service.check_typed("abcd").is_ok());
    assert!(service.check_typed("abcdé").is_ok());
}

#[test]
fn without_a_rule_every_typed_password_passes_and_hash_never_runs_it() {
    assert!(auto().check_typed("a").is_ok());
    assert_eq!(with_rule(64).hash("short").unwrap(), "echo:short");
}

#[test]
fn the_rule_belongs_to_auto_mode_only() {
    let manual = PasswordService::new(PasswordConfig::Manual(Manual::Custom(Box::new(Echo))));
    assert!(manual.check_typed("a").is_ok());
}

#[test]
fn auto_process_hashes_a_typed_value_whatever_it_looks_like_and_keeps_a_hash_set_by_code() {
    use crate::forms::FormField;
    let mut typed = crate::forms::fields::TextField::password("pwd");
    typed.set_submitted_value("echo:chosen");
    auto().auto_process(&mut typed).unwrap();
    assert_eq!(typed.value(), "echo:echo:chosen");

    let mut set = crate::forms::fields::TextField::password("pwd");
    set.set_value("echo:chosen");
    auto().auto_process(&mut set).unwrap();
    assert_eq!(set.value(), "echo:chosen");
}

#[test]
fn auto_process_refuses_an_empty_password_field() {
    let mut field = crate::forms::fields::TextField::password("pwd");
    crate::forms::FormField::set_value(&mut field, "");
    assert!(auto().auto_process(&mut field).is_err());
    assert_eq!(crate::forms::FormField::value(&field), "");
}
