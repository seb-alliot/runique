use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, extension::postgres::Type};

use crate::migration::data::enum_type::type_name;

/// Renames the value `from` of the enum type `name`. The type is shared:
/// every column that uses it sees the new name at once, rows and defaults
/// included, and nothing is written to the tables.
pub(super) async fn rename_in_type(
    manager: &SchemaManager<'_>,
    name: &str,
    from: &str,
    to: &str,
) -> Result<(), DbErr> {
    manager
        .alter_type(
            Type::alter()
                .name(Alias::new(type_name(name)))
                .rename_value(Alias::new(from), Alias::new(to))
                .to_owned(),
        )
        .await
}
