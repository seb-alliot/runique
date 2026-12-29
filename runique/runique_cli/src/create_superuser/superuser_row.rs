//! The account written in `eihwaz_users`.
use anyhow::Result;
use runique_dsl::ast::PkType;
use runique_i18n::{t, tf};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, ExprTrait, QueryFilter, QuerySelect,
    sea_query::{Alias, Expr, Query},
};

use super::{password_hash::hash_password, wizard_steps::AlgoChoice};
use crate::{
    table_runique::user::{Column, Entity},
    utils::aliases::ADb,
};

/// Whether an account already holds `value` in `column`. Only that column is
/// read: the key of the account is never decoded, so the answer doesn't
/// depend on the type it has in this project.
pub(super) async fn taken(db: &ADb, column: Column, value: &str) -> bool {
    Entity::find()
        .select_only()
        .column(column)
        .filter(column.eq(value))
        .into_tuple::<String>()
        .one(db)
        .await
        .ok()
        .flatten()
        .is_some()
}

/// Hashes the password and inserts the account: active, staff, superuser.
/// Returns its key, as text.
///
/// The row is written column by column, never through the account entity:
/// that one is compiled with the key type of this build, and the command
/// serves projects of the four types. `pk` is the project's.
pub(super) async fn insert_superuser(
    db: &ADb,
    pk: PkType,
    username: &str,
    email: &str,
    password: &str,
    algo: &AlgoChoice,
) -> Result<String> {
    let hashed = hash_password(password, algo).map_err(|e| {
        anyhow::anyhow!(tf(
            runique_i18n::keys::cli::superuser::error::HASHING_FAILED,
            &[e]
        ))
    })?;
    let now = chrono::Utc::now().naive_utc();

    let mut columns = vec![
        Column::Username,
        Column::Email,
        Column::Password,
        Column::IsActive,
        Column::IsSuperuser,
        Column::CreatedAt,
        Column::UpdatedAt,
        // Created from the command line by whoever runs the server: active
        // straight away, so activated at once.
        Column::ActivatedAt,
    ];
    let mut values: Vec<Expr> = vec![
        username.into(),
        email.into(),
        hashed.into(),
        true.into(),
        true.into(),
        now.into(),
        now.into(),
        now.into(),
    ];
    // A UUID or text key comes from the application, never from the database.
    let key = (!pk.auto_increments()).then(uuid::Uuid::now_v7);
    if let Some(key) = key {
        columns.push(Column::Id);
        values.push(if pk == PkType::String {
            key.to_string().into()
        } else {
            key.into()
        });
    }

    let insert = Query::insert()
        .into_table(Entity)
        .columns(columns)
        .values(values)?
        .to_owned();
    db.execute(&insert).await?;

    match key {
        Some(key) => Ok(key.to_string()),
        None => stored_key(db, username).await,
    }
}

/// The key the database gave the account of `username`, read as text: the
/// same query whether the column is an `integer` or a `bigint`.
async fn stored_key(db: &ADb, username: &str) -> Result<String> {
    let text = Alias::new(crate::db::sql_dialect::text_cast_type(db));
    Entity::find()
        .select_only()
        .column_as(Expr::col((Entity, Column::Id)).cast_as(text), "id")
        .filter(Column::Username.eq(username))
        .into_tuple::<String>()
        .one(db)
        .await?
        .ok_or_else(|| {
            anyhow::anyhow!(t(
                runique_i18n::keys::cli::superuser::error::ACCOUNT_NOT_READ_BACK
            ))
        })
}

/// The superuser the wizard writes, on the table the framework migration
/// creates (its `UNIQUE` and `CHECK` included): extracted from the prompts so
/// it runs without a terminal.
#[cfg(all(test, feature = "sqlite"))]
mod superuser_tests {
    use super::super::{
        superuser_wizard::wizard,
        wizard_steps::{clean_email, clean_username},
    };
    use crate::utils::password::BaseHash;
    use runique::{auth::user::BuiltinUserEntity, table_runique::EihwazUsersMigration};
    use sea_orm::{ConnectionTrait, EntityTrait, PaginatorTrait};
    use sea_orm_migration::{MigrationTrait, SchemaManager};

    use super::*;

    async fn users_db() -> ADb {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        EihwazUsersMigration
            .up(&SchemaManager::new(&conn))
            .await
            .unwrap();
        conn
    }

    /// The same connection as the framework's own handle, for its queries.
    fn framework(db: &ADb) -> runique::aliases::ADb {
        runique::aliases::ADb::from_connection(db.clone())
    }

    async fn count(db: &ADb) -> u64 {
        crate::table_runique::user::Entity::find()
            .count(db)
            .await
            .unwrap()
    }

    /// The key type of the table these tests create: the one of this build.
    fn built_pk() -> PkType {
        if cfg!(feature = "pk-uuid") {
            PkType::Uuid
        } else if cfg!(feature = "pk-string") {
            PkType::String
        } else if cfg!(feature = "big-pk") {
            PkType::I64
        } else {
            PkType::I32
        }
    }

    /// `insert_superuser` for the table of this build.
    async fn insert(
        db: &ADb,
        username: &str,
        email: &str,
        password: &str,
        algo: &AlgoChoice,
    ) -> Result<String> {
        insert_superuser(db, built_pk(), username, email, password, algo).await
    }

    #[test]
    fn username_is_trimmed_and_never_empty() {
        assert_eq!(clean_username("  bob  ").as_deref(), Some("bob"));
        assert_eq!(clean_username("b").as_deref(), Some("b"));
        assert_eq!(clean_username("   "), None);
        assert_eq!(clean_username(""), None);
    }

    #[test]
    fn email_is_trimmed_lowercased_and_needs_an_at() {
        assert_eq!(
            clean_email("  Bob@Example.COM ").as_deref(),
            Some("bob@example.com")
        );
        assert_eq!(clean_email("a@b.fr").as_deref(), Some("a@b.fr"));
        assert_eq!(clean_email("bob.example.com"), None);
        assert_eq!(clean_email("   "), None);
        // An `@` alone was enough before: the forms' rule now applies.
        assert_eq!(clean_email("@"), None);
        assert_eq!(clean_email("a@"), None);
        assert_eq!(clean_email("a b@example.com"), None);
    }

    #[tokio::test]
    async fn the_superuser_is_active_staff_superuser_and_activated() {
        let db = users_db().await;
        let key = insert(
            &db,
            "root",
            "root@example.com",
            "Campanile-2026",
            &AlgoChoice::Argon2,
        )
        .await
        .unwrap();

        let stored = BuiltinUserEntity::find_by_username(&framework(&db), "root")
            .await
            .unwrap();
        assert!(stored.is_active && stored.is_superuser);
        assert!(stored.activated_at.is_some(), "the CHECK requires it");
        assert!(stored.created_at.is_some() && stored.updated_at.is_some());
        assert_eq!(
            (stored.username.as_str(), stored.email.as_str()),
            ("root", "root@example.com")
        );
        // The key the command shows is the one the account has.
        assert_eq!(key, stored.id.to_string());
        assert_ne!(
            stored.password, "Campanile-2026",
            "never the plain password"
        );
        assert!(BaseHash::new().verify("Campanile-2026", &stored.password));
        assert!(!BaseHash::new().verify("Campanile-2027", &stored.password));
    }

    #[tokio::test]
    async fn a_taken_username_or_email_is_refused_by_the_database() {
        let db = users_db().await;
        let argon = AlgoChoice::Argon2;
        insert(&db, "root", "root@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();
        assert!(
            insert(&db, "root", "other@example.com", "Campanile-2026", &argon)
                .await
                .is_err()
        );
        assert!(
            insert(&db, "other", "root@example.com", "Campanile-2026", &argon)
                .await
                .is_err()
        );
        assert_eq!(count(&db).await, 1);
        insert(&db, "other", "other@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();
        assert_eq!(count(&db).await, 2);
    }

    /// Username and email go through bound parameters: SQL in them is stored
    /// as text, never run, and a lookup only finds the exact value.
    #[tokio::test]
    async fn sql_in_the_username_or_email_is_only_text() {
        let db = users_db().await;
        let username = "root'); DROP TABLE eihwaz_users; --";
        let email = "x' OR '1'='1@example.com";
        insert(&db, username, email, "Campanile-2026", &AlgoChoice::Argon2)
            .await
            .unwrap();

        db.execute_unprepared("SELECT 1 FROM eihwaz_users")
            .await
            .expect("the table is still there");
        let found = BuiltinUserEntity::find_by_username(&framework(&db), username)
            .await
            .unwrap();
        assert_eq!(
            (found.username.as_str(), found.email.as_str()),
            (username, email)
        );
        assert!(
            BuiltinUserEntity::find_by_username(&framework(&db), "' OR '1'='1")
                .await
                .is_none()
        );
        assert!(
            BuiltinUserEntity::find_by_email(&framework(&db), "' OR '1'='1")
                .await
                .is_none()
        );
        assert!(
            BuiltinUserEntity::find_by_username(&framework(&db), "root")
                .await
                .is_none()
        );
    }

    // A name or an email already there is seen without reading the account's
    // key; one that isn't, or SQL in its place, is not.
    #[tokio::test]
    async fn a_taken_name_or_email_is_seen_and_only_the_exact_one() {
        let db = users_db().await;
        insert(
            &db,
            "root",
            "root@example.com",
            "Campanile-2026",
            &AlgoChoice::Argon2,
        )
        .await
        .unwrap();

        assert!(taken(&db, Column::Username, "root").await);
        assert!(taken(&db, Column::Email, "root@example.com").await);
        assert!(!taken(&db, Column::Username, "roo").await);
        assert!(!taken(&db, Column::Username, "root@example.com").await);
        assert!(!taken(&db, Column::Email, "root").await);
        assert!(!taken(&db, Column::Username, "' OR '1'='1").await);
    }

    // The key read back is the stored one, and nothing is read for a name
    // that has no account.
    #[tokio::test]
    async fn the_key_is_read_back_for_the_right_account() {
        let db = users_db().await;
        let argon = AlgoChoice::Argon2;
        let first = insert(&db, "root", "root@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();
        let second = insert(&db, "other", "other@example.com", "Campanile-2026", &argon)
            .await
            .unwrap();

        assert_ne!(first, second);
        assert_eq!(stored_key(&db, "root").await.unwrap(), first);
        assert_eq!(stored_key(&db, "other").await.unwrap(), second);
        assert!(stored_key(&db, "nobody").await.is_err());
    }

    /// A provider that fails stops everything: no account without a hash.
    #[cfg(unix)]
    #[tokio::test]
    async fn no_account_when_hashing_fails() {
        let db = users_db().await;
        let missing = AlgoChoice::Custom("/nonexistent/runique-provider".into());
        let err = insert(&db, "root", "root@example.com", "Campanile-2026", &missing)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("Hashing error"), "{err}");
        assert!(
            !err.to_string().contains("Campanile-2026"),
            "the password is never shown"
        );
        assert_eq!(count(&db).await, 0);
    }

    // ─── The wizard, answered by a script ────────────────────────────────────

    use crate::create_superuser::prompter::scripted::{
        Answer::{Nothing, Password as Pw, Select as Choose, Text},
        Scripted,
    };

    /// No migration crate there: the wizard takes no lock.
    const NO_CRATE: &str = "no/such/migration/src";

    async fn run(db: &ADb, script: &Scripted) -> Result<()> {
        wizard(db, built_pk(), NO_CRATE, &mut script.clone()).await
    }

    async fn stored(db: &ADb, username: &str) -> runique::auth::user::Model {
        BuiltinUserEntity::find_by_username(&framework(db), username)
            .await
            .unwrap_or_else(|| panic!("no account {username}"))
    }

    #[tokio::test]
    async fn the_answers_make_the_superuser() {
        let db = users_db().await;
        let script = Scripted::new([
            Choose(0), // Argon2
            Text("  root  "),
            Text(" Root@Example.COM "),
            Pw("Campanile-2026"),
            Pw("Campanile-2026"),
            Choose(0), // confirm
        ]);
        run(&db, &script).await.unwrap();

        assert_eq!(script.left(), 0);
        assert_eq!(count(&db).await, 1);
        let root = stored(&db, "root").await;
        assert_eq!(root.email, "root@example.com", "trimmed and lowercased");
        assert!(root.is_active && root.is_superuser && root.activated_at.is_some());
        assert!(root.password.starts_with("$argon2"), "{}", root.password);
        assert!(BaseHash::new().verify("Campanile-2026", &root.password));
    }

    /// Each refusal asks again, the review goes back where it says, and only
    /// the last answers make the account.
    #[tokio::test]
    async fn refused_answers_are_asked_again_and_the_review_goes_back() {
        let db = users_db().await;
        insert(
            &db,
            "root",
            "root@example.com",
            "Campanile-2026",
            &AlgoChoice::Argon2,
        )
        .await
        .unwrap();
        let script = Scripted::new([
            Choose(0),
            Text("   "),  // empty
            Text("root"), // taken
            Text("admin"),
            Text("not-an-email"),
            Text("ROOT@example.com"), // taken, once lowercased
            Text("admin@example.com"),
            Pw("Short-1"),        // too short
            Pw("campanile-2026"), // no uppercase
            Pw("Campanile-2026"),
            Pw("Campanile-2027"), // mismatch: both asked again
            Pw("Campanile-2026"),
            Pw("Campanile-2026"),
            Choose(2), // modify the password
            Pw("Belvedere-2026"),
            Pw("Belvedere-2026"),
            Choose(1), // change the algorithm, then back to the review
            Choose(1), // Bcrypt
            Choose(0), // confirm
        ]);
        run(&db, &script).await.unwrap();

        assert_eq!(script.left(), 0);
        assert_eq!(count(&db).await, 2);
        let admin = stored(&db, "admin").await;
        assert_eq!(admin.email, "admin@example.com");
        assert!(
            admin.password.starts_with("$2"),
            "bcrypt: {}",
            admin.password
        );
        assert!(BaseHash::new().verify("Belvedere-2026", &admin.password));
        assert!(!BaseHash::new().verify("Campanile-2026", &admin.password));
    }

    /// Nothing to read the answers from (no terminal): the wizard stops with
    /// its error after one question, it never asks again forever.
    #[tokio::test]
    async fn no_answer_stops_the_wizard_without_an_account() {
        let db = users_db().await;
        let script = Scripted::new([Nothing]);
        let error = run(&db, &script).await.unwrap_err();
        assert_eq!(
            error.to_string(),
            t(runique_i18n::keys::cli::superuser::error::NO_ANSWER)
        );
        assert_eq!(script.asked().len(), 1);
        assert_eq!(count(&db).await, 0);
    }

    /// A question left goes back one step, down to the first, which stops.
    #[tokio::test]
    async fn leaving_each_question_goes_back_to_the_first() {
        let db = users_db().await;
        let script = Scripted::new([
            Choose(0),
            Text("admin"),
            Text("admin@example.com"),
            Nothing, // password left: back to the email
            Nothing, // email left: back to the username
            Nothing, // username left: back to the algorithm
            Nothing, // algorithm left: stop
        ]);
        assert!(run(&db, &script).await.is_err());
        assert_eq!(script.left(), 0);
        assert_eq!(count(&db).await, 0);
    }

    /// The review left without an answer is never a creation.
    #[tokio::test]
    async fn a_review_left_goes_back_to_the_password() {
        let db = users_db().await;
        let script = Scripted::new([
            Choose(0),
            Text("admin"),
            Text("admin@example.com"),
            Pw("Campanile-2026"),
            Pw("Campanile-2026"),
            Nothing, // review left: back to the password
            Pw("Belvedere-2026"),
            Pw("Belvedere-2026"),
            Choose(0),
        ]);
        run(&db, &script).await.unwrap();
        assert_eq!(script.left(), 0);
        assert!(BaseHash::new().verify("Belvedere-2026", &stored(&db, "admin").await.password));
    }
}
