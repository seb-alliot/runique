//! Tests : middleware/auth/user.rs
//! Couvre : RuniqueUser trait, BuiltinUserEntity (DB), schema()

use runique::auth::{
    BuiltinUserEntity,
    permissions::rank::Rang,
    user::{Model, runique_user::RuniqueUser},
};

use crate::helpers::{db, pk::pk};

// ─── Helper ──────────────────────────────────────────────────────────────────

fn make_model() -> Model {
    Model {
        id: pk(1),
        username: "alice".to_string(),
        email: "alice@example.com".to_string(),
        password: "hashed".to_string(),
        is_active: true,
        is_dirigeant: false,
        is_admin: false,
        is_superuser: false,
        created_at: None,
        updated_at: None,
        activated_at: Some(chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().into()),
        session_version: 0,
    }
}

// ═══════════════════════════════════════════════════════════════
// RuniqueUser trait
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_runique_user_id() {
    let model = make_model();
    assert_eq!(model.user_id(), pk(1));
}

#[test]
fn test_runique_user_username() {
    let model = make_model();
    assert_eq!(model.username(), "alice");
}

#[test]
fn test_runique_user_email() {
    let model = make_model();
    assert_eq!(model.email(), "alice@example.com");
}

#[test]
fn test_runique_user_is_active() {
    let model = make_model();
    assert!(model.is_active());
}

#[test]
fn test_runique_user_is_active_false_for_an_inactive_account() {
    let model = Model {
        is_active: false,
        ..make_model()
    };
    assert!(!model.is_active());
}

#[test]
fn test_runique_user_is_superuser_false() {
    let model = make_model();
    assert!(!model.is_superuser());
}

#[test]
fn test_runique_user_is_superuser_true() {
    let mut model = make_model();
    model.is_superuser = true;
    assert!(model.is_superuser());
}

// ═══════════════════════════════════════════════════════════════
// Rang::from(&Model)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_rang_without_flag_is_lambda() {
    assert_eq!(Rang::from(&make_model()), Rang::Lambda);
}

#[test]
fn test_rang_reads_each_flag() {
    let mut model = make_model();
    model.is_admin = true;
    assert_eq!(Rang::from(&model), Rang::Admin);
    model.is_admin = false;
    model.is_dirigeant = true;
    assert_eq!(Rang::from(&model), Rang::Dirigeant);
    model.is_dirigeant = false;
    model.is_superuser = true;
    assert_eq!(Rang::from(&model), Rang::Superuser);
}

// Two flags can't both be set (CHECK in the database); if they were, the
// highest one wins, so the account gets the strictest protection as a target.
#[test]
fn test_rang_takes_the_highest_flag() {
    let mut model = make_model();
    model.is_admin = true;
    model.is_dirigeant = true;
    assert_eq!(Rang::from(&model), Rang::Dirigeant);
    model.is_superuser = true;
    assert_eq!(Rang::from(&model), Rang::Superuser);
}

#[test]
fn test_rang_order() {
    assert!(Rang::Lambda < Rang::Admin);
    assert!(Rang::Admin < Rang::Dirigeant);
    assert!(Rang::Dirigeant < Rang::Superuser);
}

// ═══════════════════════════════════════════════════════════════
// schema()
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_schema_table_name() {
    let schema = runique::auth::user::schema();
    assert_eq!(schema.table_name, "eihwaz_users");
}

#[test]
fn test_schema_has_required_columns() {
    let schema = runique::auth::user::schema();
    let col_names: Vec<&str> = schema.columns.iter().map(|c| c.name.as_str()).collect();
    assert!(col_names.contains(&"username"));
    assert!(col_names.contains(&"email"));
    assert!(col_names.contains(&"password"));
    assert!(col_names.contains(&"is_active"));
}

#[test]
fn test_schema_has_primary_key() {
    let schema = runique::auth::user::schema();
    assert!(schema.primary_key.is_some());
    assert_eq!(schema.primary_key.as_ref().unwrap().name, "id");
}

#[cfg(feature = "pk-uuid")]
#[test]
fn test_schema_pk_is_uuid_and_not_auto_increment() {
    let schema = runique::auth::user::schema();
    let pk = schema.primary_key.unwrap();
    assert!(matches!(pk.col_type, sea_query::ColumnType::Uuid));
    assert!(
        !pk.auto_increment,
        "une PK UUID est générée côté application, jamais en DB"
    );
}

// ═══════════════════════════════════════════════════════════════
// BuiltinUserEntity — DB tests
// ═══════════════════════════════════════════════════════════════

#[cfg(feature = "pk-uuid")]
const USERS_DDL: &str = "
    CREATE TABLE eihwaz_users (
        id          BLOB PRIMARY KEY,
        username    TEXT NOT NULL UNIQUE,
        email       TEXT NOT NULL UNIQUE,
        password    TEXT NOT NULL,
        is_active   INTEGER NOT NULL DEFAULT 1,
        is_dirigeant INTEGER NOT NULL DEFAULT 0,
        is_admin    INTEGER NOT NULL DEFAULT 0,
        is_superuser INTEGER NOT NULL DEFAULT 0,
        created_at  TEXT,
        updated_at  TEXT,
        activated_at TEXT,
        session_version INTEGER NOT NULL DEFAULT 0
    )
";

#[cfg(not(feature = "pk-uuid"))]
const USERS_DDL: &str = "
    CREATE TABLE eihwaz_users (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        username    TEXT NOT NULL UNIQUE,
        email       TEXT NOT NULL UNIQUE,
        password    TEXT NOT NULL,
        is_active   INTEGER NOT NULL DEFAULT 1,
        is_dirigeant INTEGER NOT NULL DEFAULT 0,
        is_admin    INTEGER NOT NULL DEFAULT 0,
        is_superuser INTEGER NOT NULL DEFAULT 0,
        created_at  TEXT,
        updated_at  TEXT,
        activated_at TEXT,
        session_version INTEGER NOT NULL DEFAULT 0
    )
";

// Doit rester en phase avec `pk(1)` sous pk-uuid — pas de génération DB-side
// possible pour une PK Uuid, l'id est fourni explicitement.
#[cfg(feature = "pk-uuid")]
fn insert_alice_sql() -> String {
    format!(
        "INSERT INTO eihwaz_users (id, username, email, password, is_active, is_superuser, activated_at)
         VALUES ({}, 'alice', 'alice@example.com', 'hash123', 1, 0, '2026-01-01 00:00:00')",
        crate::helpers::pk::pk_sql_literal(1)
    )
}

#[cfg(not(feature = "pk-uuid"))]
fn insert_alice_sql() -> String {
    INSERT_ALICE.to_string()
}

#[cfg(not(feature = "pk-uuid"))]
const INSERT_ALICE: &str = "
    INSERT INTO eihwaz_users (username, email, password, is_active, is_superuser, activated_at)
    VALUES ('alice', 'alice@example.com', 'hash123', 1, 0, '2026-01-01 00:00:00')
";

#[tokio::test]
async fn test_find_by_id_found() {
    let db = db::fresh_db_with_schema(USERS_DDL).await;
    db::exec(&db, &insert_alice_sql()).await;
    let adb = runique::db::ADb::from_connection(db);
    let user = BuiltinUserEntity::find_by_id(&adb, pk(1)).await;
    assert!(user.is_some());
    assert_eq!(user.unwrap().username, "alice");
}

#[tokio::test]
async fn test_find_by_id_not_found() {
    let db = db::fresh_db_with_schema(USERS_DDL).await;
    let adb = runique::db::ADb::from_connection(db);
    let user = BuiltinUserEntity::find_by_id(&adb, pk(999)).await;
    assert!(user.is_none());
}

#[tokio::test]
async fn test_find_by_username_found() {
    let db = db::fresh_db_with_schema(USERS_DDL).await;
    db::exec(&db, &insert_alice_sql()).await;
    let adb = runique::db::ADb::from_connection(db);
    let user = BuiltinUserEntity::find_by_username(&adb, "alice").await;
    assert!(user.is_some());
    assert_eq!(user.unwrap().email, "alice@example.com");
}

#[tokio::test]
async fn test_find_by_username_not_found() {
    let db = db::fresh_db_with_schema(USERS_DDL).await;
    let adb = runique::db::ADb::from_connection(db);
    let user = BuiltinUserEntity::find_by_username(&adb, "nobody").await;
    assert!(user.is_none());
}

#[tokio::test]
async fn test_find_by_email_found() {
    let db = db::fresh_db_with_schema(USERS_DDL).await;
    db::exec(&db, &insert_alice_sql()).await;
    let adb = runique::db::ADb::from_connection(db);
    let user = BuiltinUserEntity::find_by_email(&adb, "alice@example.com").await;
    assert!(user.is_some());
    assert_eq!(user.unwrap().username, "alice");
}

#[tokio::test]
async fn test_find_by_email_not_found() {
    let db = db::fresh_db_with_schema(USERS_DDL).await;
    let adb = runique::db::ADb::from_connection(db);
    let user = BuiltinUserEntity::find_by_email(&adb, "ghost@example.com").await;
    assert!(user.is_none());
}

// The table is created by the framework migration, not from this schema:
// the schema has to say the same, or the admin's boot checks read a wrong table.
#[test]
fn test_schema_flags_default_to_false_like_the_table() {
    let schema = runique::auth::user::schema();
    for name in ["is_active", "is_dirigeant", "is_admin", "is_superuser"] {
        let col = schema.columns.iter().find(|c| c.name == name).unwrap();
        assert_eq!(col.default, Some(false.into()), "{name}");
    }
}

// ═══════════════════════════════════════════════════════════════
// before_save — the key of an inserted account
// ═══════════════════════════════════════════════════════════════

fn new_account(name: &str) -> runique::auth::user::ActiveModel {
    use runique::sea_orm::ActiveValue::Set;
    runique::auth::user::ActiveModel {
        username: Set(name.to_string()),
        email: Set(format!("{name}@example.com")),
        password: Set("hash123".to_string()),
        ..Default::default()
    }
}

/// An id the writer gives is the one stored, whatever the key type.
#[tokio::test]
async fn an_inserted_account_keeps_the_id_it_is_given() {
    use runique::sea_orm::{ActiveModelTrait, ActiveValue::Set};

    let db = db::fresh_db_with_schema(USERS_DDL).await;
    let mut account = new_account("bob");
    account.id = Set(pk(7));
    let saved = account.insert(&db).await.unwrap();
    assert_eq!(saved.id, pk(7));

    let adb = runique::db::ADb::from_connection(db);
    let found = BuiltinUserEntity::find_by_id(&adb, pk(7)).await.unwrap();
    assert_eq!(found.username, "bob");
    assert!(BuiltinUserEntity::find_by_id(&adb, pk(8)).await.is_none());
}

/// Without an id, the application makes it: a UUID v7 per account, never the
/// same twice, never nil.
#[cfg(feature = "pk-uuid")]
#[tokio::test]
async fn an_inserted_account_without_an_id_gets_a_fresh_uuid_v7() {
    use runique::sea_orm::ActiveModelTrait;

    let db = db::fresh_db_with_schema(USERS_DDL).await;
    let first = new_account("bob").insert(&db).await.unwrap();
    let second = new_account("carol").insert(&db).await.unwrap();
    assert_eq!(first.id.get_version_num(), 7);
    assert_eq!(second.id.get_version_num(), 7);
    assert_ne!(first.id, second.id);
    assert_ne!(first.id, pk(0));
}

/// Updating an account never changes its id, a UUID key included.
#[tokio::test]
async fn an_updated_account_keeps_its_id() {
    use runique::sea_orm::{ActiveModelTrait, ActiveValue::Set};

    let db = db::fresh_db_with_schema(USERS_DDL).await;
    let mut account = new_account("bob");
    account.id = Set(pk(7));
    let saved = account.insert(&db).await.unwrap();

    let mut changed: runique::auth::user::ActiveModel = saved.into();
    changed.email = Set("bob@elsewhere.example".to_string());
    let updated = changed.update(&db).await.unwrap();
    assert_eq!(updated.id, pk(7));
    assert_eq!(updated.email, "bob@elsewhere.example");
}
