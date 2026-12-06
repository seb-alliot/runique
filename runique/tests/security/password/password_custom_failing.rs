//! Alone in its process: `Auto` with a rule and a custom hasher that fails.
//! The rule's message is meant for the visitor and reaches them; the
//! hasher's own error stays in the log.
use std::sync::Arc;

use runique::{
    prelude::*,
    security::password::{AutoConfig, Manual, PasswordConfig, PasswordHasher, password_init},
};

#[derive(Debug, Clone)]
struct Down;

impl PasswordHasher for Down {
    fn hash(&self, _: &str) -> Result<String, String> {
        Err("pepper file /etc/app/pepper missing".into())
    }
    fn verify(&self, _: &str, _: &str) -> bool {
        false
    }
    fn is_hash(&self, _: &str) -> bool {
        false
    }
    fn algorithm_name(&self) -> &str {
        "down"
    }
}

fn init() {
    password_init(PasswordConfig::Auto(AutoConfig {
        algorithm: Manual::Custom(Box::new(Down)),
        pre_hash_hook: Some(Arc::new(|p: &str| {
            if p.len() < 8 {
                Err("too short".into())
            } else {
                Ok(())
            }
        })),
    }));
}

#[tokio::test]
async fn the_hasher_s_own_error_never_reaches_the_visitor() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("long-enough");
    let error = field.finalize().await.unwrap_err();
    assert!(!error.contains("pepper"), "{error}");
    assert!(error.contains("password"), "{error}");
    assert_eq!(field.to_value(), Ok(None));
}

#[tokio::test]
async fn the_rule_s_message_reaches_the_visitor() {
    init();
    let mut field = TextField::password("password");
    field.set_submitted_value("short");
    assert_eq!(field.finalize().await.unwrap_err(), "too short");
    assert_eq!(field.to_value(), Ok(None));
}
