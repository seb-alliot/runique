use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use crate::migration::data::{
    enum_type::type_name,
    enum_value::replace_type::{columns_of, replace_type, values_of},
};

/// Adds `value` to the enum type `name`, after the values it has, unless it
/// has it already. The type is replaced by one that holds the value:
/// PostgreSQL refuses a value given by `ALTER TYPE … ADD VALUE` until the
/// transaction ends, and `migration up` is one transaction, where a later
/// migration may use it as a default or in the rows.
pub(super) async fn add_to_type(
    manager: &SchemaManager<'_>,
    name: &str,
    value: &str,
) -> Result<(), DbErr> {
    let name = type_name(name);
    let former = values_of(manager, &name).await?;
    if former.iter().any(|known| known == value) {
        return Ok(());
    }
    let used = columns_of(manager, &name).await?;

    let values: Vec<&str> = former.iter().map(String::as_str).chain([value]).collect();
    replace_type(manager, &name, &used, &former, &values, None).await
}
