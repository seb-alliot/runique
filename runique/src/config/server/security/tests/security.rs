use super::{MIN_SECRET_KEY_LEN, secret_key_is_weak};

#[test]
fn weak_keys_are_rejected() {
    assert!(secret_key_is_weak(""), "vide");
    assert!(secret_key_is_weak("   "), "blancs uniquement");
    assert!(secret_key_is_weak("default_secret_key"), "clé par défaut");
    assert!(secret_key_is_weak("short"), "trop courte");
    assert!(
        secret_key_is_weak(&"a".repeat(MIN_SECRET_KEY_LEN - 1)),
        "31 < 32"
    );
}

#[test]
fn the_key_is_neither_printed_nor_serialized() {
    let key = "kZ9!xQ2_7pLmW4vR8nB1tY6cD3eF0sHj";
    let config = crate::config::RuniqueConfig {
        server: crate::config::ServerConfig {
            security: super::SecurityConfig {
                secret_key: key.to_string(),
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(!format!("{config:?}").contains(key));
    assert!(!serde_json::to_string(&config).unwrap().contains(key));
}

#[test]
fn strong_key_is_accepted() {
    assert!(
        !secret_key_is_weak(&"a".repeat(MIN_SECRET_KEY_LEN)),
        "32 OK"
    );
    assert!(!secret_key_is_weak("kZ9!xQ2_7pLmW4vR8nB1tY6cD3eF0sHj")); // 32 chars
}
