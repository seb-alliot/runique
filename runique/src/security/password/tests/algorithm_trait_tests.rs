use super::*;
use std::fmt::Debug;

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

#[test]
fn each_built_in_algorithm_hashes_in_its_own_format() {
    for (algorithm, prefix) in [
        (Manual::Argon2, "$argon2id$"),
        (Manual::Bcrypt, "$2"),
        (Manual::Scrypt, "$scrypt$"),
    ] {
        let hash = algorithm.hash("secret").unwrap();
        assert!(hash.starts_with(prefix), "{hash}");
        assert!(algorithm.verify("secret", &hash));
        assert!(!algorithm.verify("wrong", &hash));
        assert!(algorithm.is_hash(&hash));
    }
}

#[test]
fn a_built_in_algorithm_still_signs_in_the_accounts_of_the_other_two() {
    let bcrypt = Manual::Bcrypt.hash("secret").unwrap();
    let scrypt = Manual::Scrypt.hash("secret").unwrap();
    assert!(Manual::Argon2.verify("secret", &bcrypt));
    assert!(Manual::Argon2.verify("secret", &scrypt));
    assert!(Manual::Argon2.is_hash(&bcrypt));
    assert!(Manual::Argon2.is_hash(&scrypt));
}

#[test]
fn a_built_in_algorithm_takes_neither_a_plaintext_nor_a_custom_hash_for_its_own() {
    for algorithm in [Manual::Argon2, Manual::Bcrypt, Manual::Scrypt] {
        assert!(!algorithm.is_hash("secret"));
        assert!(!algorithm.is_hash("tagged$secret"));
        assert!(!algorithm.is_hash(""));
        assert!(!algorithm.verify("secret", "tagged$secret"));
    }
}

#[test]
fn an_unreadable_stored_value_is_refused_by_every_built_in_algorithm() {
    for algorithm in [Manual::Argon2, Manual::Bcrypt, Manual::Scrypt] {
        assert!(!algorithm.verify("secret", "not-a-hash"));
        assert!(!algorithm.verify("secret", ""));
        assert!(!algorithm.verify("", "secret"));
    }
}

#[test]
fn a_custom_algorithm_answers_for_its_own_hashes() {
    let custom = Manual::Custom(Box::new(Tagged));
    assert_eq!(custom.hash("secret").unwrap(), "tagged$secret");
    assert!(custom.verify("secret", "tagged$secret"));
    assert!(custom.is_hash("tagged$secret"));
    assert_eq!(custom.algorithm_name(), "tagged");
    let argon2 = Manual::Argon2.hash("secret").unwrap();
    assert!(!custom.is_hash(&argon2));
    assert!(!custom.is_hash("secret"));
    assert!(!custom.verify("secret", "secret"));
}

#[test]
fn a_custom_algorithm_still_signs_in_the_accounts_of_the_built_in_ones() {
    let custom = Manual::Custom(Box::new(Tagged));
    for algorithm in [Manual::Argon2, Manual::Bcrypt, Manual::Scrypt] {
        let old = algorithm.hash("secret").unwrap();
        assert!(custom.verify("secret", &old), "{old}");
        assert!(!custom.verify("wrong", &old), "{old}");
    }
}

#[test]
fn the_service_recognizes_the_hashes_of_the_configured_algorithm() {
    let custom = PasswordService::new(PasswordConfig::auto_with(Manual::Custom(Box::new(Tagged))));
    assert!(custom.is_already_hashed("tagged$secret"));
    assert!(!custom.is_already_hashed("$2b$12$abc"));
    let argon2 = PasswordService::new(PasswordConfig::auto());
    assert!(argon2.is_already_hashed("$2b$12$abc"));
    assert!(!argon2.is_already_hashed("tagged$secret"));
    let delegated = PasswordService::new(PasswordConfig::Delegated(External::GoogleOAuth));
    assert!(delegated.is_already_hashed("$2b$12$abc"));
    assert!(!delegated.is_already_hashed("secret"));
}
