use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, extension::postgres::Type};

use crate::migration::data::enum_type::type_name;

/// Adds `value` to the enum type `name`, unless it has it already.
pub(super) async fn add_to_type(
    manager: &SchemaManager<'_>,
    name: &str,
    value: &str,
) -> Result<(), DbErr> {
    manager
        .alter_type(
            Type::alter()
                .name(Alias::new(type_name(name)))
                .add_value(Alias::new(value))
                .if_not_exists()
                .to_owned(),
        )
        .await
}
