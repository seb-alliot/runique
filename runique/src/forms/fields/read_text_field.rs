use sea_orm::{Value, sea_query::ColumnType};

use crate::forms::{config::field_config::FieldConfig, data::column_value::read_field};

/// A text field's value read as its column, trimmed; text when no column
/// was given to it.
pub(crate) fn read_text_field(config: &FieldConfig) -> Result<Option<Value>, String> {
    read_field(
        config,
        config.value.trim(),
        ColumnType::String(sea_orm::sea_query::StringLen::None),
    )
}
