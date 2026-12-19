use runique_i18n::tf;
use sea_orm::DbErr;
use sea_orm_migration::SchemaManager;

use crate::migration::{
    data::{
        enum_type::type_name,
        enum_value::{
            delete::{holds, merge_in_type, merge_rows},
            replace_type::{columns_of, values_of},
        },
    },
    runtime::engine::enum_storage,
    types::EnumStorage,
    utils::{given_values::given_to, has_rows},
};

/// Takes `value` out of the enum `name`. The rows that hold it take the
/// value typed for them under the name of the migration, one of `former`;
/// an error when there are some and none was given.
///
/// Under PostgreSQL every column of the type is looked at. Under MySQL and
/// SQLite the enum is text: only the rows of `places`, as (table, column),
/// have something to change.
pub async fn execute(
    manager: &SchemaManager<'_>,
    migration: &str,
    name: &str,
    value: &str,
    former: &[&str],
    places: &[(&str, &str)],
) -> Result<(), DbErr> {
    let name = type_name(name);
    let storage = enum_storage(manager)?;
    let places: Vec<(String, String)> = match storage {
        EnumStorage::Database => {
            if !values_of(manager, &name)
                .await?
                .iter()
                .any(|known| known == value)
            {
                return Ok(());
            }
            let used = columns_of(manager, &name).await?;
            used.into_iter()
                .map(|place| (place.table, place.column))
                .collect()
        }
        EnumStorage::Text => places
            .iter()
            .map(|(table, column)| (table.to_string(), column.to_string()))
            .collect(),
    };

    let mut held = false;
    for (table, column) in &places {
        held |= has_rows(manager.get_connection(), table, holds(&name, column, value)).await?;
    }
    let taken = if held {
        let given = given_to(migration, &name, value)?
            .filter(|given| former.contains(&given.value.as_str()))
            .ok_or_else(|| {
                DbErr::Custom(tf(
                    runique_i18n::keys::cli::migrate::error::ENUM_ROWS_WITHOUT_VALUE,
                    &[name.as_str(), value],
                ))
            })?;
        Some(given.value)
    } else {
        None
    };

    match storage {
        EnumStorage::Database => merge_in_type(manager, &name, value, taken.as_deref()).await,
        EnumStorage::Text => {
            if let Some(to) = &taken {
                for (table, column) in &places {
                    merge_rows(manager, &name, (table, column), value, to).await?;
                }
            }
            Ok(())
        }
    }
}
