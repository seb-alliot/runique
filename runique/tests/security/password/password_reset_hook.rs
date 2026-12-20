//! Alone in its process: `Auto` with a rule on the typed password
//! (`pre_hash_hook`). The built-in reset judges the new password by it, as
//! the forms' `finalize` does.
#[allow(dead_code)]
#[path = "../../helpers/mod.rs"]
mod helpers;
#[allow(dead_code)]
#[path = "../../reset_modes/support.rs"]
mod support;

use std::{sync::Arc, time::Duration};

use runique::{
    db::ADb,
    forms::FormDataError,
    security::{
        password::{AutoConfig, Manual, PasswordConfig, PasswordService, password_init},
        reset_token,
    },
    utils::aliases::StrMap,
};

mod members {
    use runique::prelude::*;

    model! {
        Member,
        table: "hook_members",
        pk: id => i32,
        { secret: password [required] }
    }
}

fn config() -> PasswordConfig {
    PasswordConfig::Auto(AutoConfig {
        algorithm: Manual::Argon2,
        pre_hash_hook: Some(Arc::new(|p: &str| {
            if p.contains("Banned") {
                Err("refused by the rule".into())
            } else {
                Ok(())
            }
        })),
    })
}

async fn reset_with(password: &str) -> String {
    let (base, conn) = support::spawn(config()).await;
    let adb = ADb::from_connection(conn.clone());
    let token = reset_token::generate(&adb, helpers::pk::pk(1), Duration::from_secs(600))
        .await
        .unwrap();
    support::submit_reset_with(&base, &token, password).await;
    support::stored_password(&conn).await
}

#[tokio::test]
async fn a_password_the_rule_refuses_is_never_written_by_the_reset() {
    assert_eq!(reset_with("Banned-Pass-2026!").await, support::SEEDED_HASH);
}

#[tokio::test]
async fn a_password_the_rule_accepts_is_written_by_the_reset() {
    let stored = reset_with("Allowed-Pass-2026!").await;
    assert!(PasswordService::new(config()).verify("Allowed-Pass-2026!", &stored));
}

/// A password read from the form data follows the same rule, and the refusal
/// carries the rule's own message.
#[test]
fn a_password_the_rule_refuses_is_refused_in_the_form_data() {
    password_init(config());
    let sent = |password: &str| StrMap::from([("secret".to_string(), password.to_string())]);
    let refused = FormDataError::PasswordRefused {
        field: "secret".into(),
        message: "refused by the rule".into(),
    };
    let banned = sent("Banned-Pass-2026!");
    assert_eq!(
        members::admin_from_form(&banned, None).unwrap_err(),
        refused
    );
    assert_eq!(
        members::admin_partial_update(&banned, 1).unwrap_err(),
        refused
    );
    assert_eq!(refused.to_string(), "refused by the rule");
    assert!(members::admin_from_form(&sent("Allowed-Pass-2026!"), None).is_ok());
}
