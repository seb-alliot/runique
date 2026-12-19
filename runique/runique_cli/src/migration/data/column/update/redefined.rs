use crate::migration::{types::ParsedColumn, utils::enum_name_of};

/// Whether a column's definition changed, its name aside.
pub(super) fn redefined(prev: &ParsedColumn, curr: &ParsedColumn) -> bool {
    prev.col_type != curr.col_type
        || prev.nullable != curr.nullable
        || prev.unique != curr.unique
        || prev.has_default_now != curr.has_default_now
        || prev.default_value != curr.default_value
        || prev.max_length != curr.max_length
        || prev.decimal_len != curr.decimal_len
        // Becoming (or stopping being) an enum: `col_type` alone doesn't
        // capture this (an enum column keeps col_type "String"). Moving to
        // another enum is one too; the values of an enum that stays are
        // handled by the enum diff, not here.
        || enum_of(prev) != enum_of(curr)
}

/// The name of the enum the column uses; `None` for another type.
fn enum_of(column: &ParsedColumn) -> Option<String> {
    (!column.enum_string_values.is_empty()).then(|| enum_name_of(column))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::ColumnType;

    // Every attribute of the definition counts on its own: a column that
    // differs by one only is redefined, one that differs by none is not.
    #[test]
    fn a_column_is_redefined_by_any_one_attribute_and_by_none_other() {
        let base = || ParsedColumn {
            name: "c".into(),
            ..ParsedColumn::default()
        };
        assert!(!redefined(&base(), &base()));

        let vary = |what: &str, column: &mut ParsedColumn| match what {
            "col_type" => column.col_type = ColumnType::BigInteger,
            "nullable" => column.nullable = !column.nullable,
            "unique" => column.unique = !column.unique,
            "has_default_now" => column.has_default_now = !column.has_default_now,
            "default_value" => column.default_value = Some("0".into()),
            "max_length" => column.max_length = Some(10),
            "decimal_len" => column.decimal_len = Some((10, 2)),
            "enum_string_values" => column.enum_string_values = vec!["A".into()],
            other => panic!("unknown attribute {other}"),
        };
        for what in [
            "col_type",
            "nullable",
            "unique",
            "has_default_now",
            "default_value",
            "max_length",
            "decimal_len",
            "enum_string_values",
        ] {
            let mut changed = base();
            vary(what, &mut changed);
            assert!(redefined(&base(), &changed), "{what}");
            assert!(redefined(&changed, &base()), "{what}, the other way");
        }

        // The name is not part of the definition.
        let renamed = ParsedColumn {
            name: "d".into(),
            ..base()
        };
        assert!(!redefined(&base(), &renamed));
        // Two enums with other values are the enum diff's: both are enums.
        let (one, other) = (
            ParsedColumn {
                enum_string_values: vec!["A".into()],
                ..base()
            },
            ParsedColumn {
                enum_string_values: vec!["B".into(), "C".into()],
                ..base()
            },
        );
        assert!(!redefined(&one, &other));
    }
}
