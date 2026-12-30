//! What the framework's migrations repeat: their name, and the drop of a table.
use sea_query::{Alias, Table, TableDropStatement};

/// Declares a migration of the framework under the name it is recorded by in
/// every existing database: that name never changes.
macro_rules! framework_migration {
    ($(#[$doc:meta])* $migration:ident = $name:expr) => {
        $(#[$doc])*
        pub struct $migration;

        impl sea_orm_migration::MigrationName for $migration {
            fn name(&self) -> &str {
                $name
            }
        }
    };
}
pub(crate) use framework_migration;

/// `DROP TABLE <table>`.
pub(crate) fn dropped(table: &str) -> TableDropStatement {
    Table::drop().table(Alias::new(table)).to_owned()
}
