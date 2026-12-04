//! The framework's own migrations, one table each: `up` creates the table,
//! `down` drops it. On SQLite: the tables are shared on the other engines.

use runique::migrations_table::{
    EihwazHistoryMigration, EihwazResetTokensMigration, EihwazSessionsMigration,
    EihwazUsersMigration,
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
