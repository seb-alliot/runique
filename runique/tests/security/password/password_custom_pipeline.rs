//! Alone in its process: the whole password pipeline with a custom hasher in
//! `Auto` — a form hashes and writes, the sign-in verifies through the trait,
//! an unknown name is checked against the hasher's own dummy, the built-in
//! reset hashes with it, an account still under a built-in algorithm is
//! rewritten with it at sign-in. The global config is set once, the same in
//! every test.
#[allow(dead_code)]
#[path = "../../helpers/mod.rs"]
mod helpers;
#[path = "../../reset_modes/support.rs"]
mod support;

use std::{
    sync::{Mutex, Once},
    time::Duration,
};

use runique::{
    auth::authenticate_user,
    db::ADb,
    prelude::*,
    security::{
        password::{BaseHash, Manual, PasswordConfig, PasswordHasher, password_init},
        reset_token,
    },
};

use helpers::{db, framework_tables::USERS_DDL, pk::pk};

/// Every hash `verify` was handed, to see the sign-in went through the trait.
static VERIFIED: Mutex<Vec<String>> = Mutex::new(Vec::new());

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
        VERIFIED.lock().unwrap().push(hash.to_string());
        hash == format!("rev${}", password.chars().rev().collect::<String>())
    }
    fn is_hash(&self, value: &str) -> bool {
        value.starts_with("rev$")
    }
    fn algorithm_name(&self) -> &str {
        "reversed"
    }
}

fn config() -> PasswordConfig {
    PasswordConfig::auto_with(Manual::Custom(Box::new(Reversed)))
}

fn init() {
    static INIT: Once = Once::new();
    INIT.call_once(|| password_init(config()));
}

fn custom_hash(password: &str) -> String {
    Reversed.hash(password).unwrap()
}

fn verified(hash: &str) -> bool {
    VERIFIED.lock().unwrap().iter().any(|h| h == hash)
}

#[cfg(feature = "test-utils")]
async fn activate(db: &ADb, username: &str) {
    runique::sea_orm::ConnectionTrait::execute_unprepared(
        db,
        &format!(
            "UPDATE eihwaz_users SET is_active = 1, activated_at = '2026-01-01 00:00:00' WHERE username = '{username}'"
        ),
    )
    .await
    .unwrap();
}

#[cfg(feature = "test-utils")]
#[form(schema = runique_users, fields = [username, email, password])]
pub struct SignupForm;
#[cfg(feature = "test-utils")]
impl RuniqueForm for SignupForm {}

const TYPED: &str = "Campanile-2026";

#[cfg(feature = "test-utils")]
#[tokio::test]
async fn a_signup_form_stores_the_custom_hash_and_the_sign_in_verifies_it() {
    use std::collections::HashMap;

    use axum::http::Method;
    use helpers::{handler_req::build_handler_req, server::build_engine_with};

    init();
    let conn = db::fresh_db().await;
    db::exec(&conn, USERS_DDL).await;
    let adb = ADb::from_connection(conn.clone());
    let engine = build_engine_with(|e| e.db = adb.clone()).await;
    let body: HashMap<String, String> = [
        (runique::forms::constants::FORM_NAME_KEY, "signup"),
        ("username", "bob"),
        ("email", "bob@example.com"),
        ("password", TYPED),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    let request = build_handler_req(engine, None, body, Method::POST).await;

    let validated = ValidationForm::try_form(request.form::<SignupForm>("signup"), &request)
        .await
        .unwrap_or_else(|form| panic!("valid form: {:?}", form.forms().errors()));
    assert!(
        validated.save(&adb).await.is_ok(),
        "the save creates the account"
    );

    let stored = BuiltinUserEntity::find_by_username(&adb, "bob")
        .await
        .expect("the account exists")
        .password;
    assert_eq!(stored, custom_hash(TYPED), "written as the custom hash");

    activate(&adb, "bob").await;
    assert!(authenticate_user(&adb, "bob", TYPED).await.is_some());
    assert!(verified(&stored), "verified through the trait");
    assert!(
        authenticate_user(&adb, "bob", "Campanile-2027")
            .await
            .is_none()
    );
}

#[tokio::test]
async fn an_unknown_name_is_checked_against_the_hasher_s_own_dummy() {
    init();
    let conn = db::fresh_db().await;
    db::exec(&conn, USERS_DDL).await;
    let adb = ADb::from_connection(conn);

    assert!(authenticate_user(&adb, "nobody", TYPED).await.is_none());
    assert!(
        verified(&custom_hash("__runique_dummy__")),
        "the dummy went to the trait's verify, in the hasher's format"
    );
}

#[tokio::test]
async fn the_built_in_reset_hashes_with_the_custom_hasher() {
    init();
    let (base, conn) = support::spawn(config()).await;
    let adb = ADb::from_connection(conn.clone());
    let token = reset_token::generate(&adb, pk(1), Duration::from_secs(600))
        .await
        .unwrap();

    support::submit_reset(&base, &token).await;

    let stored = support::stored_password(&conn).await;
    assert_eq!(stored, custom_hash(support::NEW_PASSWORD));
    assert!(
        authenticate_user(&adb, "alice", support::NEW_PASSWORD)
            .await
            .is_some()
    );
    assert!(verified(&stored), "verified through the trait");
}

#[tokio::test]
async fn an_account_under_a_built_in_algorithm_is_rewritten_with_the_custom_hasher_at_sign_in() {
    use runique::auth::user;

    init();
    let conn = db::fresh_db().await;
    db::exec(&conn, USERS_DDL).await;
    let adb = ADb::from_connection(conn.clone());
    let legacy = BaseHash::new().hash(TYPED, &Manual::Argon2).unwrap();
    user::ActiveModel {
        id: Set(pk(1)),
        username: Set("carol".into()),
        email: Set("carol@example.com".into()),
        password: Set(legacy.clone()),
        is_active: Set(true),
        activated_at: Set(Some(Utc::now().naive_utc())),
        ..Default::default()
    }
    .insert(&conn)
    .await
    .expect("account");

    assert!(
        authenticate_user(&adb, "carol", "Campanile-2027")
            .await
            .is_none()
    );
    let stored = |adb: ADb| async move {
        BuiltinUserEntity::find_by_username(&adb, "carol")
            .await
            .expect("the account exists")
            .password
    };
    assert_eq!(
        stored(adb.clone()).await,
        legacy,
        "a wrong password rewrites nothing"
    );

    let signed_in = authenticate_user(&adb, "carol", TYPED)
        .await
        .expect("the old hash still signs in");
    assert_eq!(signed_in.password, custom_hash(TYPED));
    assert_eq!(
        stored(adb.clone()).await,
        custom_hash(TYPED),
        "rewritten with the custom hasher"
    );
    assert!(authenticate_user(&adb, "carol", TYPED).await.is_some());
}
