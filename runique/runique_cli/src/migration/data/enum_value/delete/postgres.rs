use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use super::{array_rows::merge_in_arrays, rows::merge_rows};
use crate::migration::data::{
    enum_type::type_name,
    enum_value::replace_type::{columns_of, replace_type, values_of},
};

/// Takes the value `from` out of the enum type `name`, its rows taking `to`;
/// without it, no row holds `from`.
/// PostgreSQL takes no value out of a type: the type is replaced by one
/// without it, `from` becoming `to` in the defaults too.
///
/// Nothing when the type doesn't have the value (any more).
pub(in crate::migration::data::enum_value) async fn merge_in_type(
    manager: &SchemaManager<'_>,
    name: &str,
    from: &str,
    to: Option<&str>,
) -> Result<(), DbErr> {
    let of_database = type_name(name);
    let former = values_of(manager, &of_database).await?;
    if !former.iter().any(|value| value == from) {
        return Ok(());
    }
    let used = columns_of(manager, &of_database).await?;

    if let Some(to) = to {
        for place in &used {
            let array = place.array;
            let place = (place.table.as_str(), place.column.as_str());
            if array {
                merge_in_arrays(manager, name, place, from, to).await?;
            } else {
                merge_rows(manager, name, place, from, to).await?;
            }
        }
    }

    let values: Vec<&str> = former
        .iter()
        .map(String::as_str)
        .filter(|value| *value != from)
        .collect();
    let merged = to.map(|to| (from, to));
    replace_type(manager, &of_database, &used, &former, &values, merged).await
}
