//! Alone in its process: `Auto` with a custom hasher whose `is_hash` never
//! recognizes its own hashes. What `finalize` hashed is still written once,
//! never twice: the field keeps the hash it made, it doesn't guess it.
use runique::{
    prelude::*,
    security::password::{Manual, PasswordConfig, PasswordHasher, password_init},
};

#[derive(Debug, Clone)]
struct Blind;

impl PasswordHasher for Blind {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(format!(
            "rev${}",
            password.chars().rev().collect::<String>()
        ))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash == self.hash(password).unwrap()
    }
    fn is_hash(&self, _: &str) -> bool {
        false
    }
    fn algorithm_name(&self) -> &str {
        "blind"
    }
}

fn init() {
    password_init(PasswordConfig::auto_with(Manual::Custom(Box::new(Blind))));
}

#[tokio::test]
async fn the_hash_finalize_made_leaves_once_without_is_hash() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("secret");
    field.finalize().await.unwrap();
    field.finalize().await.unwrap();
    assert_eq!(field.value(), "rev$terces");
    assert_eq!(field.to_value(), Ok(Some("rev$terces".into())));
}

#[tokio::test]
async fn a_hash_set_by_code_is_hashed_again_when_is_hash_cannot_tell() {
    init();
    let mut field = TextField::password("password");
    field.set_value("rev$terces");
    assert_eq!(field.to_value(), Ok(None));
    field.finalize().await.unwrap();
    assert_eq!(field.value(), "rev$secret$ver");
}
