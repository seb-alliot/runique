use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, extension::postgres::Type};

use crate::migration::data::enum_type::type_name;

/// Renames the enum type `from` to `to`, in place: columns hold a type by
/// what it is, not by its name, and follow without being written to.
pub(super) async fn rename_in_place(
    manager: &SchemaManager<'_>,
    from: &str,
    to: &str,
) -> Result<(), DbErr> {
    manager
        .alter_type(
            Type::alter()
                .name(Alias::new(type_name(from)))
                .rename_to(Alias::new(type_name(to)))
                .to_owned(),
        )
        .await
}
