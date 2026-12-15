//! The framework's own migrations, one table each: `up` creates the table,
//! `down` drops it. On SQLite: the tables are shared on the other engines.

use runique::migrations_table::{
    AdminTableMigration, EihwazHistoryMigration, EihwazIndexesMigration,
    EihwazResetTokensMigration, EihwazSessionsMigration, EihwazUsersMigration,
};
use sea_orm_migration::{MigrationTrait, SchemaManager};

use crate::helpers::db;

#[tokio::test]
async fn each_framework_migration_creates_its_table_and_its_way_back_drops_it() {
    let conn = db::fresh_db().await;
    let manager = SchemaManager::new(&conn);
    // The three tables reference the accounts.
    EihwazUsersMigration
        .up(&manager)
        .await
        .expect("users table");

    let migrations: [(&str, &dyn MigrationTrait); 3] = [
        ("eihwaz_sessions", &EihwazSessionsMigration),
        ("eihwaz_history", &EihwazHistoryMigration),
        ("eihwaz_reset_tokens", &EihwazResetTokensMigration),
    ];
    for (table, migration) in migrations {
        assert!(!manager.has_table(table).await.unwrap(), "{table} at first");
        migration.up(&manager).await.expect(table);
        assert!(manager.has_table(table).await.unwrap(), "{table} created");
        migration.down(&manager).await.expect(table);
        assert!(!manager.has_table(table).await.unwrap(), "{table} dropped");
    }
}

// The indexes migration of `runique`, the one a project's `lib.rs` calls:
// each index it adds is there after `up` and gone after `down`.
#[tokio::test]
async fn the_indexes_migration_adds_its_indexes_and_its_way_back_drops_them() {
    let conn = db::fresh_db().await;
    let manager = SchemaManager::new(&conn);
    EihwazUsersMigration
        .up(&manager)
        .await
        .expect("users table");
    AdminTableMigration
        .up(&manager)
        .await
        .expect("admin tables");
    EihwazResetTokensMigration
        .up(&manager)
        .await
        .expect("reset tokens table");

    let indexes = [
        ("eihwaz_groupes", "idx_eihwaz_groupes_responsable_id"),
        ("eihwaz_groupes", "idx_eihwaz_groupes_repris_par"),
        ("eihwaz_users_groupes", "idx_eihwaz_users_groupes_groupe_id"),
        ("eihwaz_sessions", "idx_eihwaz_sessions_user_id"),
        ("eihwaz_reset_tokens", "idx_eihwaz_reset_tokens_expires_at"),
    ];
    EihwazIndexesMigration.up(&manager).await.expect("indexes");
    for (table, index) in indexes {
        assert!(
            manager.has_index(table, index).await.unwrap(),
            "{index} created"
        );
    }
    EihwazIndexesMigration
        .down(&manager)
        .await
        .expect("indexes");
    for (table, index) in indexes {
        assert!(
            !manager.has_index(table, index).await.unwrap(),
            "{index} dropped"
        );
    }
}
