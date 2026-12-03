use super::{DestructiveItem, decimal_may_shrink, length_may_shrink};
use crate::migration::types::ParsedColumn;

/// What a column of `table` redefined from `from` to `to` may lose: its type
/// changed, or its entry into or exit from an enum (an enum column keeps the
/// type of its values, the change is in `enum_string_values`); and, the type
/// kept, the column made required, its length or its decimal narrowed.
pub(super) fn of_update(
    table: &str,
    from: &ParsedColumn,
    to: &ParsedColumn,
) -> Vec<DestructiveItem> {
    let (table, column) = (table.to_string(), to.name.clone());
    let enum_name = |col: &ParsedColumn| col.enum_name.clone().unwrap_or_default();
    let mut found = Vec::new();
    if from.col_type != to.col_type {
        found.push(DestructiveItem::ChangeType {
            table: table.clone(),
            column: column.clone(),
            from: from.col_type.to_string(),
            to: to.col_type.to_string(),
        });
    } else if from.enum_string_values.is_empty() != to.enum_string_values.is_empty() {
        found.push(match to.enum_string_values.is_empty() {
            true => DestructiveItem::LeaveEnum {
                table: table.clone(),
                column: column.clone(),
                enum_name: enum_name(from),
                to: to.col_type.to_string(),
            },
            false => DestructiveItem::EnterEnum {
                table: table.clone(),
                column: column.clone(),
                enum_name: enum_name(to),
                from: from.col_type.to_string(),
            },
        });
    }
    if from.col_type != to.col_type {
        return found;
    }
    if from.nullable && !to.nullable {
        found.push(DestructiveItem::MakeRequired {
            table: table.clone(),
            column: column.clone(),
        });
    }
    if length_may_shrink(from.max_length, to.max_length) {
        found.push(DestructiveItem::NarrowLength {
            table: table.clone(),
            column: column.clone(),
            from: from.max_length,
            to: to.max_length,
        });
    }
    if decimal_may_shrink(from.decimal_len, to.decimal_len) {
        found.push(DestructiveItem::NarrowDecimal {
            table,
            column,
            from: from.decimal_len,
            to: to.decimal_len,
        });
    }
    found
}
