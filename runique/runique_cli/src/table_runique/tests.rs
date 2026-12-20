//! The framework's tables, applied on an in-memory SQLite and read back
//! through what the database refuses and accepts.
use runique_dsl::{ast::PkType, pk_alias, with_project_pk};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use sea_orm_migration::{MigrationTrait, SchemaManager};
use sea_query::{PostgresQueryBuilder, SqliteQueryBuilder, TableCreateStatement};

use super::{
    eihwaz_migration::EihwazMigrationMigration,
    migrations_table::*,
    table_name::{
        GROUPES, GROUPES_DROITS, HISTORY, MIGRATION, RESET_TOKENS, SESSIONS, USERS, USERS_GROUPES,
    },
};

async fn bare_db() -> DatabaseConnection {
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    db.execute_unprepared("PRAGMA foreign_keys = ON")
        .await
        .unwrap();
    db
}

async fn users_db() -> DatabaseConnection {
    let db = bare_db().await;
    EihwazUsersMigration
        .up(&SchemaManager::new(&db))
        .await
        .unwrap();
    db
}

async fn framework_db() -> DatabaseConnection {
    let db = users_db().await;
    let manager = SchemaManager::new(&db);
    AdminTableMigration.up(&manager).await.unwrap();
    EihwazHistoryMigration.up(&manager).await.unwrap();
    EihwazResetTokensMigration.up(&manager).await.unwrap();
    EihwazMigrationMigration.up(&manager).await.unwrap();
    db
}

/// The key of the account `n`, as a SQL literal of this build's key type.
fn pk_lit(n: u32) -> String {
    match pk_alias() {
        PkType::Uuid | PkType::String => format!("'00000000-0000-7000-8000-{n:012}'"),
        PkType::I32 | PkType::I64 => n.to_string(),
    }
}

async fn run(db: &DatabaseConnection, sql: &str) -> Result<(), String> {
    db.execute_unprepared(sql)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

async fn accepted(db: &DatabaseConnection, sql: &str) {
    if let Err(error) = run(db, sql).await {
        panic!("{sql} was refused: {error}");
    }
}

async fn refused(db: &DatabaseConnection, sql: &str, reason: &str) {
    match run(db, sql).await {
        Ok(()) => panic!("{sql} was accepted"),
        Err(error) => assert!(error.contains(reason), "{sql}: {error}"),
    }
}

/// `SELECT COUNT(*) FROM <from>`.
async fn count(db: &DatabaseConnection, from: &str) -> i64 {
    let sql = format!("SELECT COUNT(*) AS n FROM {from}");
    db.query_one_raw(Statement::from_string(DbBackend::Sqlite, sql))
        .await
        .unwrap()
        .unwrap()
        .try_get::<i64>("", "n")
        .unwrap()
}

async fn has_table(db: &DatabaseConnection, name: &str) -> bool {
    SchemaManager::new(db).has_table(name).await.unwrap()
}

async fn has_index(db: &DatabaseConnection, table: &str, name: &str) -> bool {
    SchemaManager::new(db).has_index(table, name).await.unwrap()
}

async fn user(db: &DatabaseConnection, n: u32) {
    accepted(
        db,
        &format!(
            "INSERT INTO eihwaz_users (id, username, email, password) \
             VALUES ({}, 'u{n}', 'u{n}@x.fr', 'h')",
            pk_lit(n)
        ),
    )
    .await;
}

/// An account written with `columns` set to `values`, on top of the required ones.
fn user_with(n: u32, columns: &str, values: &str) -> String {
    format!(
        "INSERT INTO eihwaz_users (id, username, email, password, {columns}) \
         VALUES ({}, 'u{n}', 'u{n}@x.fr', 'h', {values})",
        pk_lit(n)
    )
}

const ACTIVATED: &str = "'2026-01-01 00:00:00'";

async fn groupe(db: &DatabaseConnection, nom: &str, responsable: u32) {
    accepted(
        db,
        &format!(
            "INSERT INTO eihwaz_groupes (nom, responsable_id) VALUES ('{nom}', {})",
            pk_lit(responsable)
        ),
    )
    .await;
}

/// A row of rights: `holder` is `("groupe_id", "1")` or `("user_id", pk)`.
fn droit(holder: (&str, &str), key: &str, colonne: &str, flag: Option<&str>) -> String {
    let (holder_col, holder_val) = holder;
    match flag {
        Some(flag) => format!(
            "INSERT INTO eihwaz_groupes_droits ({holder_col}, resource_key, colonne, {flag}) \
             VALUES ({holder_val}, '{key}', '{colonne}', 1)"
        ),
        None => format!(
            "INSERT INTO eihwaz_groupes_droits ({holder_col}, resource_key, colonne) \
             VALUES ({holder_val}, '{key}', '{colonne}')"
        ),
    }
}

const KEYS: [PkType; 4] = [PkType::I32, PkType::I64, PkType::Uuid, PkType::String];

/// The type written right after `"column"` in a rendered statement.
fn type_of(sql: &str, column: &str) -> String {
    let marker = format!("\"{column}\" ");
    let from = sql
        .find(&marker)
        .unwrap_or_else(|| panic!("no {column} in {sql}"))
        + marker.len();
    sql[from..].split([' ', ',']).next().unwrap().to_string()
}

fn expected_reference(ty: PkType) -> &'static str {
    match ty {
        PkType::I32 => "integer",
        PkType::I64 => "bigint",
        PkType::Uuid => "uuid",
        PkType::String => "varchar",
    }
}

mod names {
    use super::*;

    // Only the keys no index starts with get one: not the account of a reset
    // token (unique), nor that of a membership (head of the primary key), nor
    // those of the rights (heads of their unique indexes).
    #[test]
    fn only_the_keys_no_index_starts_with_get_one() {
        let names: Vec<String> = create_framework_fk_indexes()
            .iter()
            .filter_map(|index| index.get_index_spec().get_name().map(str::to_string))
            .collect();
        assert_eq!(
            names,
            [
                "idx_eihwaz_groupes_responsable_id",
                "idx_eihwaz_groupes_repris_par",
                "idx_eihwaz_users_groupes_groupe_id",
                "idx_eihwaz_sessions_user_id",
            ]
        );
    }

    #[test]
    fn each_table_has_the_name_the_migrations_create_it_under() {
        assert_eq!(USERS, "eihwaz_users");
        assert_eq!(GROUPES, "eihwaz_groupes");
        assert_eq!(GROUPES_DROITS, "eihwaz_groupes_droits");
        assert_eq!(USERS_GROUPES, "eihwaz_users_groupes");
        assert_eq!(SESSIONS, "eihwaz_sessions");
        assert_eq!(HISTORY, "eihwaz_history");
        assert_eq!(RESET_TOKENS, "eihwaz_reset_tokens");
        assert_eq!(MIGRATION, "eihwaz_migration");
    }

    #[test]
    fn the_resource_keys_are_those_a_group_never_targets() {
        use super::super::resource_key as key;
        assert_eq!(key::USERS, "users");
        assert_eq!(key::GROUPES, "groupes");
        assert_eq!(key::DROITS, "droits");
        assert_eq!(key::USERS_GROUPES, "users_groupes");
        assert_eq!(
            key::FRAMEWORK_KEYS,
            ["users", "groupes", "droits", "users_groupes"]
        );
    }

    #[test]
    fn the_names_of_the_checks_are_the_ones_the_database_reports() {
        assert_eq!(
            ACTIVE_NEEDS_ACTIVATION,
            "eihwaz_users_active_needs_activation"
        );
        assert_eq!(ONE_RANK_AT_MOST, "eihwaz_users_one_rank_at_most");
        assert_eq!(DROITS_ONE_HOLDER, "eihwaz_groupes_droits_one_holder");
        assert_eq!(
            DROITS_GROUP_NEVER_FRAMEWORK,
            "eihwaz_groupes_droits_group_never_framework"
        );
        assert_eq!(
            DROITS_COLUMN_ROW_FLAGS,
            "eihwaz_groupes_droits_column_row_flags"
        );
    }
}

mod key_type {
    use super::*;

    fn rendered_under(ty: PkType, statement: impl Fn() -> String) -> String {
        with_project_pk(ty, statement)
    }

    #[test]
    fn the_accounts_key_follows_the_type_of_the_project() {
        for ty in KEYS {
            let sql = rendered_under(ty, || {
                create_eihwaz_users_table().to_string(PostgresQueryBuilder)
            });
            let expected = match ty {
                PkType::I32 => "integer",
                PkType::I64 => "bigint",
                PkType::Uuid => "uuid",
                PkType::String => "varchar",
            };
            assert_eq!(type_of(&sql, "id"), expected, "{ty:?}: {sql}");
            assert_eq!(
                sql.contains("\"id\" integer GENERATED BY DEFAULT AS IDENTITY")
                    || sql.contains("\"id\" bigint GENERATED BY DEFAULT AS IDENTITY"),
                ty.auto_increments(),
                "{ty:?}: {sql}"
            );
        }
    }

    #[test]
    fn only_an_integer_key_is_auto_incremented() {
        for ty in KEYS {
            let sql = rendered_under(ty, || {
                create_eihwaz_users_table().to_string(SqliteQueryBuilder)
            });
            assert_eq!(
                sql.contains("AUTOINCREMENT"),
                ty.auto_increments(),
                "{ty:?}: {sql}"
            );
        }
    }

    #[test]
    fn every_column_pointing_at_an_account_has_the_type_of_its_key() {
        for ty in KEYS {
            let expected = expected_reference(ty);
            let render = |build: fn() -> TableCreateStatement| {
                with_project_pk(ty, || build().to_string(PostgresQueryBuilder))
            };
            let groupes = render(create_eihwaz_groupes_table);
            assert_eq!(type_of(&groupes, "responsable_id"), expected, "{ty:?}");
            assert_eq!(type_of(&groupes, "repris_par"), expected, "{ty:?}");
            let others = [
                (
                    create_eihwaz_groupes_droits_table as fn() -> TableCreateStatement,
                    "user_id",
                ),
                (create_eihwaz_history_table, "user_id"),
                (create_eihwaz_reset_tokens_table, "user_id"),
                (create_eihwaz_sessions_table, "user_id"),
                (create_eihwaz_users_groupes_table, "user_id"),
            ];
            for (build, column) in others {
                let sql = render(build);
                assert_eq!(type_of(&sql, column), expected, "{ty:?}: {sql}");
            }
        }
    }

    #[test]
    fn the_other_keys_keep_their_own_types() {
        let render = |build: fn() -> TableCreateStatement| build().to_string(PostgresQueryBuilder);
        let identity = |build: fn() -> TableCreateStatement, ty: &str| {
            let sql = render(build);
            assert!(
                sql.contains(&format!("\"id\" {ty} GENERATED BY DEFAULT AS IDENTITY")),
                "{sql}"
            );
        };
        identity(create_eihwaz_groupes_table, "integer");
        identity(create_eihwaz_history_table, "bigint");
        identity(create_eihwaz_reset_tokens_table, "bigint");
        identity(create_eihwaz_sessions_table, "integer");
        assert_eq!(
            type_of(&render(create_eihwaz_groupes_droits_table), "groupe_id"),
            "integer"
        );
        assert_eq!(
            type_of(&render(create_eihwaz_users_groupes_table), "groupe_id"),
            "integer"
        );
    }

    #[tokio::test]
    async fn only_an_integer_key_is_generated_by_the_database() {
        let db = users_db().await;
        let insert =
            "INSERT INTO eihwaz_users (username, email, password) VALUES ('{}', '{}@x.fr', 'h')";
        let first = insert.replace("{}", "a");
        let second = insert.replace("{}", "b");
        if !pk_alias().auto_increments() {
            refused(&db, &first, "NOT NULL constraint failed").await;
            assert_eq!(count(&db, "eihwaz_users").await, 0);
        } else {
            accepted(&db, &first).await;
            accepted(&db, &second).await;
            assert_eq!(count(&db, "eihwaz_users WHERE id = 1").await, 1);
            assert_eq!(count(&db, "eihwaz_users WHERE id = 2").await, 1);
        }
    }
}

mod up_and_down {
    use super::*;

    #[tokio::test]
    async fn the_accounts_migration_creates_its_table_and_down_takes_it_away() {
        let db = bare_db().await;
        let manager = SchemaManager::new(&db);
        assert!(!has_table(&db, USERS).await);
        EihwazUsersMigration.up(&manager).await.unwrap();
        assert!(has_table(&db, USERS).await);
        EihwazUsersMigration.down(&manager).await.unwrap();
        assert!(!has_table(&db, USERS).await);
    }

    #[tokio::test]
    async fn the_admin_migration_creates_four_tables_and_down_takes_them_away() {
        let db = users_db().await;
        let manager = SchemaManager::new(&db);
        let tables = [GROUPES, GROUPES_DROITS, USERS_GROUPES, SESSIONS];
        for table in tables {
            assert!(!has_table(&db, table).await, "{table}");
        }
        AdminTableMigration.up(&manager).await.unwrap();
        for table in tables {
            assert!(has_table(&db, table).await, "{table}");
        }
        assert!(has_index(&db, GROUPES_DROITS, "uq_eihwaz_groupes_droits_groupe").await);
        assert!(has_index(&db, GROUPES_DROITS, "uq_eihwaz_groupes_droits_user").await);
        AdminTableMigration.down(&manager).await.unwrap();
        for table in tables {
            assert!(!has_table(&db, table).await, "{table}");
        }
        assert!(has_table(&db, USERS).await);
    }

    #[tokio::test]
    async fn the_sessions_migration_creates_its_table_and_down_takes_it_away() {
        let db = users_db().await;
        let manager = SchemaManager::new(&db);
        EihwazSessionsMigration.up(&manager).await.unwrap();
        assert!(has_table(&db, SESSIONS).await);
        EihwazSessionsMigration.down(&manager).await.unwrap();
        assert!(!has_table(&db, SESSIONS).await);
        EihwazSessionsMigration.down(&manager).await.unwrap();
    }

    #[tokio::test]
    async fn the_history_migration_creates_its_table_and_indexes_and_down_takes_it_away() {
        let db = users_db().await;
        let manager = SchemaManager::new(&db);
        EihwazHistoryMigration.up(&manager).await.unwrap();
        assert!(has_table(&db, HISTORY).await);
        assert!(has_index(&db, HISTORY, "idx_eihwaz_history_object").await);
        assert!(has_index(&db, HISTORY, "idx_eihwaz_history_user").await);
        EihwazHistoryMigration.down(&manager).await.unwrap();
        assert!(!has_table(&db, HISTORY).await);
    }

    #[tokio::test]
    async fn the_reset_tokens_migration_creates_its_table_and_down_takes_it_away() {
        let db = users_db().await;
        let manager = SchemaManager::new(&db);
        EihwazResetTokensMigration.up(&manager).await.unwrap();
        assert!(has_table(&db, RESET_TOKENS).await);
        EihwazResetTokensMigration.down(&manager).await.unwrap();
        assert!(!has_table(&db, RESET_TOKENS).await);
        EihwazResetTokensMigration.down(&manager).await.unwrap();
    }

    // The keys no index covers and the expiry of the reset tokens get their
    // index; down takes them away and leaves the tables.
    #[tokio::test]
    async fn the_indexes_migration_creates_its_indexes_and_down_takes_them_away() {
        let db = framework_db().await;
        let manager = SchemaManager::new(&db);
        let indexes = [
            (GROUPES, "idx_eihwaz_groupes_responsable_id"),
            (GROUPES, "idx_eihwaz_groupes_repris_par"),
            (USERS_GROUPES, "idx_eihwaz_users_groupes_groupe_id"),
            (SESSIONS, "idx_eihwaz_sessions_user_id"),
            (RESET_TOKENS, "idx_eihwaz_reset_tokens_expires_at"),
        ];
        EihwazIndexesMigration.up(&manager).await.unwrap();
        for (table, index) in indexes {
            assert!(has_index(&db, table, index).await, "{index} created");
        }
        EihwazIndexesMigration.down(&manager).await.unwrap();
        for (table, index) in indexes {
            assert!(!has_index(&db, table, index).await, "{index} dropped");
        }
        assert!(has_table(&db, SESSIONS).await);
        assert!(has_table(&db, RESET_TOKENS).await);
    }

    #[tokio::test]
    async fn the_migration_table_migration_creates_its_table_and_down_takes_it_away() {
        let db = bare_db().await;
        let manager = SchemaManager::new(&db);
        EihwazMigrationMigration.up(&manager).await.unwrap();
        assert!(has_table(&db, MIGRATION).await);
        EihwazMigrationMigration.down(&manager).await.unwrap();
        assert!(!has_table(&db, MIGRATION).await);
        EihwazMigrationMigration.down(&manager).await.unwrap();
    }
}

mod users {
    use super::*;

    #[tokio::test]
    async fn a_new_account_is_inactive_without_rank_and_at_version_zero() {
        let db = users_db().await;
        user(&db, 1).await;
        let flags = [
            "is_active = 0",
            "is_dirigeant = 0",
            "is_admin = 0",
            "is_superuser = 0",
            "session_version = 0",
            "created_at IS NULL",
            "updated_at IS NULL",
            "activated_at IS NULL",
        ];
        for flag in flags {
            assert_eq!(
                count(&db, &format!("eihwaz_users WHERE {flag}")).await,
                1,
                "{flag}"
            );
        }
    }

    #[tokio::test]
    async fn an_active_account_that_was_never_activated_is_refused() {
        let db = users_db().await;
        refused(
            &db,
            &user_with(1, "is_active", "1"),
            ACTIVE_NEEDS_ACTIVATION,
        )
        .await;
        assert_eq!(count(&db, "eihwaz_users").await, 0);
    }

    #[tokio::test]
    async fn an_active_account_that_was_activated_is_accepted() {
        let db = users_db().await;
        accepted(
            &db,
            &user_with(1, "is_active, activated_at", &format!("1, {ACTIVATED}")),
        )
        .await;
        assert_eq!(count(&db, "eihwaz_users WHERE is_active = 1").await, 1);
    }

    #[tokio::test]
    async fn an_inactive_account_is_accepted_activated_or_not() {
        let db = users_db().await;
        accepted(&db, &user_with(1, "is_active", "0")).await;
        accepted(
            &db,
            &user_with(2, "is_active, activated_at", &format!("0, {ACTIVATED}")),
        )
        .await;
        assert_eq!(count(&db, "eihwaz_users").await, 2);
    }

    #[tokio::test]
    async fn an_active_account_is_refused_again_once_its_activation_is_taken_away() {
        let db = users_db().await;
        accepted(
            &db,
            &user_with(1, "is_active, activated_at", &format!("1, {ACTIVATED}")),
        )
        .await;
        refused(
            &db,
            "UPDATE eihwaz_users SET activated_at = NULL",
            ACTIVE_NEEDS_ACTIVATION,
        )
        .await;
    }

    #[tokio::test]
    async fn no_rank_and_each_rank_alone_are_accepted() {
        let db = users_db().await;
        accepted(&db, &user_with(1, "is_admin", "0")).await;
        accepted(&db, &user_with(2, "is_superuser", "1")).await;
        accepted(&db, &user_with(3, "is_dirigeant", "1")).await;
        accepted(&db, &user_with(4, "is_admin", "1")).await;
        assert_eq!(count(&db, "eihwaz_users").await, 4);
    }

    #[tokio::test]
    async fn two_ranks_on_the_same_account_are_refused_in_every_pair() {
        let db = users_db().await;
        for (n, columns) in [
            (1, "is_superuser, is_dirigeant"),
            (2, "is_superuser, is_admin"),
            (3, "is_dirigeant, is_admin"),
        ] {
            refused(&db, &user_with(n, columns, "1, 1"), ONE_RANK_AT_MOST).await;
        }
        assert_eq!(count(&db, "eihwaz_users").await, 0);
    }

    #[tokio::test]
    async fn the_three_ranks_on_the_same_account_are_refused() {
        let db = users_db().await;
        refused(
            &db,
            &user_with(1, "is_superuser, is_dirigeant, is_admin", "1, 1, 1"),
            ONE_RANK_AT_MOST,
        )
        .await;
    }

    #[tokio::test]
    async fn a_second_rank_is_refused_on_an_existing_account() {
        let db = users_db().await;
        accepted(&db, &user_with(1, "is_admin", "1")).await;
        refused(
            &db,
            "UPDATE eihwaz_users SET is_superuser = 1",
            ONE_RANK_AT_MOST,
        )
        .await;
        accepted(
            &db,
            "UPDATE eihwaz_users SET is_admin = 0, is_superuser = 1",
        )
        .await;
    }

    #[tokio::test]
    async fn the_username_and_the_email_are_each_unique() {
        let db = users_db().await;
        user(&db, 1).await;
        let other = |n: u32, username: &str, email: &str| {
            format!(
                "INSERT INTO eihwaz_users (id, username, email, password) \
                 VALUES ({}, '{username}', '{email}', 'h')",
                pk_lit(n)
            )
        };
        refused(
            &db,
            &other(2, "u1", "other@x.fr"),
            "UNIQUE constraint failed",
        )
        .await;
        refused(
            &db,
            &other(3, "other", "u1@x.fr"),
            "UNIQUE constraint failed",
        )
        .await;
        accepted(&db, &other(4, "other", "other@x.fr")).await;
    }

    #[tokio::test]
    async fn the_key_is_unique() {
        let db = users_db().await;
        user(&db, 1).await;
        refused(
            &db,
            &format!(
                "INSERT INTO eihwaz_users (id, username, email, password) \
                 VALUES ({}, 'z', 'z@x.fr', 'h')",
                pk_lit(1)
            ),
            "UNIQUE constraint failed",
        )
        .await;
    }

    #[tokio::test]
    async fn the_username_the_email_and_the_password_are_required() {
        let db = users_db().await;
        for (columns, values) in [
            ("email, password", "'a@x.fr', 'h'"),
            ("username, password", "'a', 'h'"),
            ("username, email", "'a', 'a@x.fr'"),
        ] {
            refused(
                &db,
                &format!(
                    "INSERT INTO eihwaz_users (id, {columns}) VALUES ({}, {values})",
                    pk_lit(1)
                ),
                "NOT NULL constraint failed",
            )
            .await;
        }
    }
}

mod groupes {
    use super::*;

    #[tokio::test]
    async fn a_new_group_is_active_and_not_staff_without_a_substitute() {
        let db = framework_db().await;
        user(&db, 1).await;
        groupe(&db, "g", 1).await;
        let wanted = "eihwaz_groupes WHERE is_staff = 0 AND is_active = 1 AND repris_par IS NULL";
        assert_eq!(count(&db, wanted).await, 1);
    }

    #[tokio::test]
    async fn the_keys_of_the_groups_are_generated() {
        let db = framework_db().await;
        user(&db, 1).await;
        groupe(&db, "a", 1).await;
        groupe(&db, "b", 1).await;
        assert_eq!(
            count(&db, "eihwaz_groupes WHERE id = 1 AND nom = 'a'").await,
            1
        );
        assert_eq!(
            count(&db, "eihwaz_groupes WHERE id = 2 AND nom = 'b'").await,
            1
        );
    }

    #[tokio::test]
    async fn a_group_needs_a_name_and_a_responsible_account() {
        let db = framework_db().await;
        user(&db, 1).await;
        refused(
            &db,
            &format!(
                "INSERT INTO eihwaz_groupes (responsable_id) VALUES ({})",
                pk_lit(1)
            ),
            "NOT NULL constraint failed",
        )
        .await;
        refused(
            &db,
            "INSERT INTO eihwaz_groupes (nom) VALUES ('g')",
            "NOT NULL constraint failed",
        )
        .await;
    }

    #[tokio::test]
    async fn the_name_of_a_group_is_unique() {
        let db = framework_db().await;
        user(&db, 1).await;
        groupe(&db, "g", 1).await;
        refused(
            &db,
            &format!(
                "INSERT INTO eihwaz_groupes (nom, responsable_id) VALUES ('g', {})",
                pk_lit(1)
            ),
            "UNIQUE constraint failed",
        )
        .await;
    }

    #[tokio::test]
    async fn the_responsible_account_and_the_substitute_must_exist() {
        let db = framework_db().await;
        user(&db, 1).await;
        refused(
            &db,
            &format!(
                "INSERT INTO eihwaz_groupes (nom, responsable_id) VALUES ('g', {})",
                pk_lit(9)
            ),
            "FOREIGN KEY constraint failed",
        )
        .await;
        refused(
            &db,
            &format!(
                "INSERT INTO eihwaz_groupes (nom, responsable_id, repris_par) VALUES ('g', {}, {})",
                pk_lit(1),
                pk_lit(9)
            ),
            "FOREIGN KEY constraint failed",
        )
        .await;
    }

    #[tokio::test]
    async fn the_responsible_account_cannot_be_deleted() {
        let db = framework_db().await;
        user(&db, 1).await;
        groupe(&db, "g", 1).await;
        refused(
            &db,
            "DELETE FROM eihwaz_users",
            "FOREIGN KEY constraint failed",
        )
        .await;
        assert_eq!(count(&db, "eihwaz_users").await, 1);
    }

    #[tokio::test]
    async fn deleting_the_substitute_keeps_the_group_and_empties_the_substitute() {
        let db = framework_db().await;
        user(&db, 1).await;
        user(&db, 2).await;
        accepted(
            &db,
            &format!(
                "INSERT INTO eihwaz_groupes (nom, responsable_id, repris_par) VALUES ('g', {}, {})",
                pk_lit(1),
                pk_lit(2)
            ),
        )
        .await;
        assert_eq!(
            count(&db, "eihwaz_groupes WHERE repris_par IS NOT NULL").await,
            1
        );
        accepted(
            &db,
            &format!("DELETE FROM eihwaz_users WHERE id = {}", pk_lit(2)),
        )
        .await;
        assert_eq!(
            count(&db, "eihwaz_groupes WHERE repris_par IS NULL").await,
            1
        );
    }
}

mod droits {
    use super::*;

    async fn with_group() -> DatabaseConnection {
        let db = framework_db().await;
        user(&db, 1).await;
        groupe(&db, "g", 1).await;
        db
    }

    fn of_group(key: &str, colonne: &str, flag: Option<&str>) -> String {
        droit(("groupe_id", "1"), key, colonne, flag)
    }

    fn of_user(n: u32, key: &str, colonne: &str, flag: Option<&str>) -> String {
        droit(("user_id", &pk_lit(n)), key, colonne, flag)
    }

    #[tokio::test]
    async fn a_new_row_has_no_column_and_no_right() {
        let db = with_group().await;
        accepted(&db, &of_group("articles", "", None)).await;
        let wanted = "eihwaz_groupes_droits WHERE colonne = '' \
            AND can_create = 0 AND can_read = 0 AND can_read_own = 0 AND can_update = 0 \
            AND can_update_own = 0 AND can_delete = 0 AND can_delete_own = 0";
        assert_eq!(count(&db, wanted).await, 1);
    }

    #[tokio::test]
    async fn a_row_without_column_takes_the_empty_one() {
        let db = with_group().await;
        accepted(
            &db,
            "INSERT INTO eihwaz_groupes_droits (groupe_id, resource_key) VALUES (1, 'articles')",
        )
        .await;
        assert_eq!(
            count(&db, "eihwaz_groupes_droits WHERE colonne = ''").await,
            1
        );
    }

    #[tokio::test]
    async fn a_row_needs_a_resource_key() {
        let db = with_group().await;
        refused(
            &db,
            "INSERT INTO eihwaz_groupes_droits (groupe_id) VALUES (1)",
            "NOT NULL constraint failed",
        )
        .await;
    }

    #[tokio::test]
    async fn a_row_belongs_to_exactly_one_group_or_one_account() {
        let db = with_group().await;
        accepted(&db, &of_group("articles", "", None)).await;
        user(&db, 2).await;
        accepted(&db, &of_user(2, "articles", "", None)).await;
        refused(
            &db,
            &format!(
                "INSERT INTO eihwaz_groupes_droits (groupe_id, user_id, resource_key) \
                 VALUES (1, {}, 'other')",
                pk_lit(2)
            ),
            DROITS_ONE_HOLDER,
        )
        .await;
        refused(
            &db,
            "INSERT INTO eihwaz_groupes_droits (resource_key) VALUES ('other')",
            DROITS_ONE_HOLDER,
        )
        .await;
        assert_eq!(count(&db, "eihwaz_groupes_droits").await, 2);
    }

    #[tokio::test]
    async fn a_group_never_targets_a_framework_table() {
        let db = with_group().await;
        for key in ["users", "groupes", "droits", "users_groupes"] {
            refused(&db, &of_group(key, "", None), DROITS_GROUP_NEVER_FRAMEWORK).await;
        }
        assert_eq!(count(&db, "eihwaz_groupes_droits").await, 0);
    }

    #[tokio::test]
    async fn a_group_targets_the_tables_of_the_site() {
        let db = with_group().await;
        accepted(&db, &of_group("articles", "", None)).await;
        accepted(&db, &of_group("user", "", None)).await;
        accepted(&db, &of_group("users_extra", "", None)).await;
    }

    #[tokio::test]
    async fn an_account_may_target_a_framework_table() {
        let db = with_group().await;
        user(&db, 2).await;
        for key in ["users", "groupes", "droits", "users_groupes"] {
            accepted(&db, &of_user(2, key, "", None)).await;
        }
        assert_eq!(count(&db, "eihwaz_groupes_droits").await, 4);
    }

    #[tokio::test]
    async fn a_column_row_only_reads_creates_or_updates() {
        let db = with_group().await;
        for flag in ["can_create", "can_read", "can_update"] {
            accepted(&db, &of_group("articles", &format!("c_{flag}"), Some(flag))).await;
        }
        accepted(&db, &of_group("articles", "plain", None)).await;
    }

    #[tokio::test]
    async fn a_column_row_never_holds_an_own_right_or_a_delete() {
        let db = with_group().await;
        for flag in [
            "can_read_own",
            "can_update_own",
            "can_delete",
            "can_delete_own",
        ] {
            refused(
                &db,
                &of_group("articles", "title", Some(flag)),
                DROITS_COLUMN_ROW_FLAGS,
            )
            .await;
        }
        assert_eq!(count(&db, "eihwaz_groupes_droits").await, 0);
    }

    #[tokio::test]
    async fn a_whole_table_row_holds_every_right() {
        let db = with_group().await;
        for (n, flag) in [
            "can_create",
            "can_read",
            "can_read_own",
            "can_update",
            "can_update_own",
            "can_delete",
            "can_delete_own",
        ]
        .into_iter()
        .enumerate()
        {
            accepted(&db, &of_group(&format!("t{n}"), "", Some(flag))).await;
        }
        assert_eq!(count(&db, "eihwaz_groupes_droits").await, 7);
    }

    #[tokio::test]
    async fn a_row_per_group_table_and_column_is_unique() {
        let db = with_group().await;
        groupe(&db, "h", 1).await;
        accepted(&db, &of_group("articles", "", None)).await;
        refused(
            &db,
            &of_group("articles", "", None),
            "UNIQUE constraint failed",
        )
        .await;
        accepted(&db, &of_group("articles", "title", None)).await;
        refused(
            &db,
            &of_group("articles", "title", None),
            "UNIQUE constraint failed",
        )
        .await;
        accepted(&db, &of_group("other", "", None)).await;
        accepted(&db, &droit(("groupe_id", "2"), "articles", "", None)).await;
    }

    #[tokio::test]
    async fn a_row_per_account_table_and_column_is_unique() {
        let db = with_group().await;
        user(&db, 2).await;
        user(&db, 3).await;
        accepted(&db, &of_user(2, "articles", "", None)).await;
        refused(
            &db,
            &of_user(2, "articles", "", None),
            "UNIQUE constraint failed",
        )
        .await;
        accepted(&db, &of_user(2, "articles", "title", None)).await;
        accepted(&db, &of_user(2, "other", "", None)).await;
        accepted(&db, &of_user(3, "articles", "", None)).await;
    }

    #[tokio::test]
    async fn the_group_and_the_account_of_a_row_must_exist() {
        let db = with_group().await;
        refused(
            &db,
            &droit(("groupe_id", "9"), "articles", "", None),
            "FOREIGN KEY constraint failed",
        )
        .await;
        refused(
            &db,
            &of_user(9, "articles", "", None),
            "FOREIGN KEY constraint failed",
        )
        .await;
    }

    #[tokio::test]
    async fn deleting_a_group_or_an_account_deletes_its_rows() {
        let db = with_group().await;
        user(&db, 2).await;
        accepted(&db, &of_group("articles", "", None)).await;
        accepted(&db, &of_user(2, "articles", "", None)).await;
        accepted(&db, "DELETE FROM eihwaz_groupes").await;
        assert_eq!(
            count(&db, "eihwaz_groupes_droits WHERE groupe_id IS NOT NULL").await,
            0
        );
        assert_eq!(count(&db, "eihwaz_groupes_droits").await, 1);
        accepted(
            &db,
            &format!("DELETE FROM eihwaz_users WHERE id = {}", pk_lit(2)),
        )
        .await;
        assert_eq!(count(&db, "eihwaz_groupes_droits").await, 0);
    }
}

mod users_groupes {
    use super::*;

    fn member(user_n: u32, groupe: u32) -> String {
        format!(
            "INSERT INTO eihwaz_users_groupes (user_id, groupe_id) VALUES ({}, {groupe})",
            pk_lit(user_n)
        )
    }

    async fn with_two_groups() -> DatabaseConnection {
        let db = framework_db().await;
        user(&db, 1).await;
        user(&db, 2).await;
        groupe(&db, "a", 1).await;
        groupe(&db, "b", 1).await;
        db
    }

    #[tokio::test]
    async fn an_account_joins_several_groups_and_a_group_several_accounts() {
        let db = with_two_groups().await;
        accepted(&db, &member(2, 1)).await;
        accepted(&db, &member(2, 2)).await;
        accepted(&db, &member(1, 1)).await;
        assert_eq!(count(&db, "eihwaz_users_groupes").await, 3);
    }

    #[tokio::test]
    async fn an_account_joins_a_group_once() {
        let db = with_two_groups().await;
        accepted(&db, &member(2, 1)).await;
        refused(&db, &member(2, 1), "UNIQUE constraint failed").await;
    }

    #[tokio::test]
    async fn both_ends_of_a_membership_are_required() {
        let db = with_two_groups().await;
        refused(
            &db,
            "INSERT INTO eihwaz_users_groupes (groupe_id) VALUES (1)",
            "NOT NULL constraint failed",
        )
        .await;
        refused(
            &db,
            &format!(
                "INSERT INTO eihwaz_users_groupes (user_id) VALUES ({})",
                pk_lit(2)
            ),
            "NOT NULL constraint failed",
        )
        .await;
    }

    #[tokio::test]
    async fn both_ends_of_a_membership_must_exist() {
        let db = with_two_groups().await;
        refused(&db, &member(9, 1), "FOREIGN KEY constraint failed").await;
        refused(&db, &member(2, 9), "FOREIGN KEY constraint failed").await;
    }

    #[tokio::test]
    async fn deleting_either_end_deletes_the_membership() {
        let db = with_two_groups().await;
        accepted(&db, &member(2, 1)).await;
        accepted(&db, &member(2, 2)).await;
        accepted(&db, "DELETE FROM eihwaz_groupes WHERE id = 1").await;
        assert_eq!(
            count(&db, "eihwaz_users_groupes WHERE groupe_id = 1").await,
            0
        );
        assert_eq!(count(&db, "eihwaz_users_groupes").await, 1);
        accepted(
            &db,
            &format!("DELETE FROM eihwaz_users WHERE id = {}", pk_lit(2)),
        )
        .await;
        assert_eq!(count(&db, "eihwaz_users_groupes").await, 0);
    }
}

mod sessions {
    use super::*;

    fn session(user_n: u32, cookie: &str) -> String {
        format!(
            "INSERT INTO eihwaz_sessions (cookie_id, user_id, session_id, expires_at) \
             VALUES ('{cookie}', {}, 's', '2026-01-01 00:00:00')",
            pk_lit(user_n)
        )
    }

    #[tokio::test]
    async fn a_session_is_accepted_without_data_and_its_key_is_generated() {
        let db = framework_db().await;
        user(&db, 1).await;
        accepted(&db, &session(1, "a")).await;
        accepted(&db, &session(1, "b")).await;
        assert_eq!(
            count(&db, "eihwaz_sessions WHERE id = 1 AND session_data IS NULL").await,
            1
        );
        assert_eq!(count(&db, "eihwaz_sessions WHERE id = 2").await, 1);
    }

    #[tokio::test]
    async fn the_cookie_of_a_session_is_unique() {
        let db = framework_db().await;
        user(&db, 1).await;
        user(&db, 2).await;
        accepted(&db, &session(1, "a")).await;
        refused(&db, &session(2, "a"), "UNIQUE constraint failed").await;
    }

    #[tokio::test]
    async fn a_session_needs_its_cookie_its_account_its_id_and_its_expiry() {
        let db = framework_db().await;
        user(&db, 1).await;
        let user_id = pk_lit(1);
        for (columns, values) in [
            (
                "user_id, session_id, expires_at",
                format!("{user_id}, 's', '2026-01-01'"),
            ),
            (
                "cookie_id, session_id, expires_at",
                "'a', 's', '2026-01-01'".to_string(),
            ),
            (
                "cookie_id, user_id, expires_at",
                format!("'a', {user_id}, '2026-01-01'"),
            ),
            (
                "cookie_id, user_id, session_id",
                format!("'a', {user_id}, 's'"),
            ),
        ] {
            refused(
                &db,
                &format!("INSERT INTO eihwaz_sessions ({columns}) VALUES ({values})"),
                "NOT NULL constraint failed",
            )
            .await;
        }
    }

    #[tokio::test]
    async fn the_account_of_a_session_must_exist() {
        let db = framework_db().await;
        refused(&db, &session(9, "a"), "FOREIGN KEY constraint failed").await;
    }

    #[tokio::test]
    async fn deleting_an_account_deletes_its_sessions() {
        let db = framework_db().await;
        user(&db, 1).await;
        user(&db, 2).await;
        accepted(&db, &session(1, "a")).await;
        accepted(&db, &session(2, "b")).await;
        accepted(
            &db,
            &format!("DELETE FROM eihwaz_users WHERE id = {}", pk_lit(1)),
        )
        .await;
        assert_eq!(count(&db, "eihwaz_sessions WHERE cookie_id = 'a'").await, 0);
        assert_eq!(count(&db, "eihwaz_sessions WHERE cookie_id = 'b'").await, 1);
    }
}

mod history {
    use super::*;

    const REQUIRED: [(&str, &str); 7] = [
        ("resource_key", "'articles'"),
        ("object_pk", "'1'"),
        ("object_repr", "'x'"),
        ("action", "'update'"),
        ("user_id", "USER"),
        ("username", "'u'"),
        ("created_at", "'2026-01-01 00:00:00'"),
    ];

    fn entry(omit: Option<&str>, user_n: u32) -> String {
        let (columns, values): (Vec<_>, Vec<_>) = REQUIRED
            .iter()
            .filter(|(column, _)| Some(*column) != omit)
            .map(|(column, value)| {
                let value = if *value == "USER" {
                    pk_lit(user_n)
                } else {
                    value.to_string()
                };
                (column.to_string(), value)
            })
            .unzip();
        format!(
            "INSERT INTO eihwaz_history ({}) VALUES ({})",
            columns.join(", "),
            values.join(", ")
        )
    }

    #[tokio::test]
    async fn an_entry_needs_every_column_but_the_summary_and_the_batch() {
        let db = framework_db().await;
        user(&db, 1).await;
        accepted(&db, &entry(None, 1)).await;
        assert_eq!(
            count(
                &db,
                "eihwaz_history WHERE summary IS NULL AND batch_id IS NULL"
            )
            .await,
            1
        );
        for (column, _) in REQUIRED {
            refused(&db, &entry(Some(column), 1), "NOT NULL constraint failed").await;
        }
        assert_eq!(count(&db, "eihwaz_history").await, 1);
    }

    #[tokio::test]
    async fn the_keys_of_the_entries_are_generated() {
        let db = framework_db().await;
        user(&db, 1).await;
        accepted(&db, &entry(None, 1)).await;
        accepted(&db, &entry(None, 1)).await;
        assert_eq!(count(&db, "eihwaz_history WHERE id = 2").await, 1);
    }

    #[tokio::test]
    async fn an_entry_survives_the_deletion_of_its_account() {
        let db = framework_db().await;
        user(&db, 1).await;
        accepted(&db, &entry(None, 1)).await;
        accepted(
            &db,
            &format!("DELETE FROM eihwaz_users WHERE id = {}", pk_lit(1)),
        )
        .await;
        assert_eq!(count(&db, "eihwaz_history").await, 1);
    }

    #[tokio::test]
    async fn an_entry_may_name_an_account_that_does_not_exist() {
        let db = framework_db().await;
        accepted(&db, &entry(None, 9)).await;
    }
}

mod reset_tokens {
    use super::*;

    fn token(user_n: u32, hash: &str) -> String {
        format!(
            "INSERT INTO eihwaz_reset_tokens (token_hash, user_id, expires_at) \
             VALUES ('{hash}', {}, '2026-01-01 00:00:00')",
            pk_lit(user_n)
        )
    }

    #[tokio::test]
    async fn a_token_is_accepted_and_its_key_is_generated() {
        let db = framework_db().await;
        user(&db, 1).await;
        user(&db, 2).await;
        accepted(&db, &token(1, "a")).await;
        accepted(&db, &token(2, "b")).await;
        assert_eq!(count(&db, "eihwaz_reset_tokens WHERE id = 2").await, 1);
    }

    #[tokio::test]
    async fn the_hash_of_a_token_is_unique() {
        let db = framework_db().await;
        user(&db, 1).await;
        user(&db, 2).await;
        accepted(&db, &token(1, "a")).await;
        refused(&db, &token(2, "a"), "UNIQUE constraint failed").await;
    }

    #[tokio::test]
    async fn an_account_holds_one_token_at_a_time() {
        let db = framework_db().await;
        user(&db, 1).await;
        accepted(&db, &token(1, "a")).await;
        refused(&db, &token(1, "b"), "UNIQUE constraint failed").await;
    }

    #[tokio::test]
    async fn a_token_needs_its_hash_its_account_and_its_expiry() {
        let db = framework_db().await;
        user(&db, 1).await;
        let user_id = pk_lit(1);
        for (columns, values) in [
            ("user_id, expires_at", format!("{user_id}, '2026-01-01'")),
            ("token_hash, expires_at", "'a', '2026-01-01'".to_string()),
            ("token_hash, user_id", format!("'a', {user_id}")),
        ] {
            refused(
                &db,
                &format!("INSERT INTO eihwaz_reset_tokens ({columns}) VALUES ({values})"),
                "NOT NULL constraint failed",
            )
            .await;
        }
    }

    #[tokio::test]
    async fn the_account_of_a_token_must_exist_and_its_deletion_deletes_the_token() {
        let db = framework_db().await;
        refused(&db, &token(9, "a"), "FOREIGN KEY constraint failed").await;
        user(&db, 1).await;
        accepted(&db, &token(1, "a")).await;
        accepted(
            &db,
            &format!("DELETE FROM eihwaz_users WHERE id = {}", pk_lit(1)),
        )
        .await;
        assert_eq!(count(&db, "eihwaz_reset_tokens").await, 0);
    }
}

mod migration_runs {
    use super::*;

    fn run_row(version: u32, migration: &str) -> String {
        format!(
            "INSERT INTO eihwaz_migration (version, migration) VALUES ({version}, '{migration}')"
        )
    }

    #[tokio::test]
    async fn a_migration_is_recorded_once_per_version() {
        let db = framework_db().await;
        accepted(&db, &run_row(1, "m_a")).await;
        refused(&db, &run_row(1, "m_a"), "UNIQUE constraint failed").await;
        accepted(&db, &run_row(1, "m_b")).await;
        accepted(&db, &run_row(2, "m_a")).await;
        assert_eq!(count(&db, "eihwaz_migration").await, 3);
    }

    #[tokio::test]
    async fn a_row_needs_its_version_and_its_migration() {
        let db = framework_db().await;
        refused(
            &db,
            "INSERT INTO eihwaz_migration (migration) VALUES ('m_a')",
            "NOT NULL constraint failed",
        )
        .await;
        refused(
            &db,
            "INSERT INTO eihwaz_migration (version) VALUES (1)",
            "NOT NULL constraint failed",
        )
        .await;
    }
}
