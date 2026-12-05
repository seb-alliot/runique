//! Alone in its process: the global password config is `Manual` with a
//! custom hasher. `finalize` doesn't hash in `Manual`: the dev does, and the
//! form only gives a value the hasher recognizes as its hash.
use runique::{
    prelude::*,
    security::password::{
        Manual, PasswordConfig, PasswordHasher, PasswordService, password_get, password_init,
    },
};

#[derive(Debug, Clone)]
struct Reversed;

impl PasswordHasher for Reversed {
    fn hash(&self, password: &str) -> Result<String, String> {
        Ok(format!(
            "rev${}",
            password.chars().rev().collect::<String>()
        ))
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        hash == self.hash(password).unwrap()
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("rev$")
    }
    fn algorithm_name(&self) -> &str {
        "reversed"
    }
}

fn init() {
    password_init(PasswordConfig::manual(Manual::Custom(Box::new(Reversed))));
}

#[tokio::test]
async fn in_manual_a_plaintext_password_never_leaves() {
    init();
    for submitted in [false, true] {
        let mut field = TextField::password("password");
        if submitted {
            field.set_submitted_value("secret");
        } else {
            field.set_value("secret");
        }
        field.finalize().await.unwrap();
        assert_eq!(field.value(), "secret", "not hashed in Manual");
        assert_eq!(field.to_value(), Ok(None));
    }
}

#[tokio::test]
async fn in_manual_the_hash_the_dev_made_leaves_as_is() {
    init();
    let hash = PasswordService::new(password_get()).hash("secret").unwrap();
    let mut field = TextField::password("password");
    field.set_value(&hash);
    field.finalize().await.unwrap();
    assert_eq!(field.value(), "rev$terces");
    assert_eq!(field.to_value(), Ok(Some("rev$terces".into())));
}
