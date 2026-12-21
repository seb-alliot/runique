use sea_orm::{ColumnTrait, EntityTrait, IdenStatic, Iterable};
#[cfg(feature = "admin")]
use serde_json::Value;

/// `row`, read from the table of `E`, with each value under the name of its
/// field instead of its column's: the two differ under `column:` and
/// `columns:`, and the forms, the rights and the pages all use the field's.
#[cfg(feature = "admin")]
pub(crate) fn by_field_name<E: EntityTrait>(row: Value) -> Value {
    let Value::Object(values) = row else {
        return row;
    };
    let named = values
        .into_iter()
        .map(|(key, value)| (field_name::<E>(&key).map_or(key, str::to_string), value))
        .collect();
    Value::Object(named)
}

/// The field of `E` stored in the database column `column`.
pub(crate) fn field_name<E: EntityTrait>(column: &str) -> Option<&'static str> {
    E::Column::iter()
        .find(|c| c.as_str() == column)
        .map(|c| c.json_key())
}
