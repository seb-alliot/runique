//! The type changes `--force` let through and that are not migrated yet.
use super::UpdateColumn;

/// The line that tells a column whose type changed: `--force` let it
/// through, but its migration holds a warning comment only while the
/// snapshot records the new type, so the database keeps the old one. `None`
/// for any other change: one to or from an enum is migrated
/// (`data::enum_column::update`) and isn't told.
pub(crate) fn check(updated: &UpdateColumn) -> Option<String> {
    let (old, new) = (&updated.from, &updated.to);
    (old.col_type != new.col_type
        && old.enum_string_values.is_empty() == new.enum_string_values.is_empty())
    .then(|| {
        format!(
            "  {}.{}: {} -> {}",
            updated.table, old.name, old.col_type, new.col_type
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::{ColumnType, ParsedColumn};

    fn column(col_type: &str, enum_values: &[&str], nullable: bool) -> ParsedColumn {
        ParsedColumn {
            name: "c".into(),
            col_type: ColumnType::from_name(col_type).expect("the name of a column type"),
            nullable,
            enum_string_values: enum_values.iter().map(|v| v.to_string()).collect(),
            ..ParsedColumn::default()
        }
    }

    fn updated(from: ParsedColumn, to: ParsedColumn) -> UpdateColumn {
        UpdateColumn {
            table: "t".into(),
            name: "c".into(),
            from,
            to,
        }
    }

    // Only a plain type change is told: a change to or from an enum is
    // migrated, and a column whose other attributes changed isn't concerned.
    #[test]
    fn only_a_plain_type_change_is_told_as_unmigrated() {
        let plain = updated(
            column("Integer", &[], false),
            column("BigInteger", &[], false),
        );
        assert_eq!(
            check(&plain),
            Some("  t.c: Integer -> BigInteger".to_string())
        );

        let to_enum = updated(column("String", &[], false), column("Enum", &["a"], false));
        assert_eq!(check(&to_enum), None);

        let nullable = updated(column("String", &[], true), column("String", &[], false));
        assert_eq!(check(&nullable), None);
    }
}
