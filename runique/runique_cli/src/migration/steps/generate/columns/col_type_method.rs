use crate::migration::types::{ColumnType, ParsedColumn};

#[doc = include_str!("../../../../../doc-tests/migration/migration_col_type.md")]
/// The `ColumnDef` type method for a column, with its length, or its
/// precision and scale, when it has one.
pub fn col_type_method(column: &ParsedColumn) -> String {
    match (column.col_type, column.max_length, column.decimal_len) {
        (ColumnType::String, Some(n), _) => format!("string_len({n})"),
        (ColumnType::Binary, Some(n), _) => format!("binary_len({n})"),
        (ColumnType::VarBinary, n, _) => format!("var_binary({})", n.unwrap_or(255)),
        (ColumnType::Decimal, _, Some((p, s))) => format!("decimal_len({p}, {s})"),
        (col_type, _, _) => col_type.method().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(
        col_type: ColumnType,
        max_length: Option<u32>,
        decimal_len: Option<(u32, u32)>,
    ) -> String {
        col_type_method(&ParsedColumn {
            col_type,
            max_length,
            decimal_len,
            ..ParsedColumn::default()
        })
    }

    #[test]
    fn a_string_takes_its_length_when_it_has_one() {
        assert_eq!(of(ColumnType::String, Some(40), None), "string_len(40)");
        assert_eq!(of(ColumnType::String, None, None), "string()");
    }

    #[test]
    fn a_binary_takes_its_length_when_it_has_one() {
        assert_eq!(of(ColumnType::Binary, Some(16), None), "binary_len(16)");
        assert_eq!(of(ColumnType::Binary, None, None), "binary()");
    }

    #[test]
    fn a_var_binary_always_has_a_length() {
        assert_eq!(of(ColumnType::VarBinary, Some(32), None), "var_binary(32)");
        assert_eq!(of(ColumnType::VarBinary, None, None), "var_binary(255)");
    }

    #[test]
    fn a_decimal_takes_its_precision_and_scale_when_it_has_them() {
        assert_eq!(
            of(ColumnType::Decimal, None, Some((10, 2))),
            "decimal_len(10, 2)"
        );
        assert_eq!(of(ColumnType::Decimal, Some(5), None), "decimal()");
    }

    // Any other type keeps its own call, even given a length or a precision:
    // those belong to the four types above.
    #[test]
    fn any_other_type_is_its_own_method_whatever_it_is_given() {
        assert_eq!(of(ColumnType::Integer, None, None), "integer()");
        assert_eq!(of(ColumnType::Text, Some(9), Some((1, 1))), "text()");
        assert_eq!(of(ColumnType::Enum, None, None), "string()");
    }
}
