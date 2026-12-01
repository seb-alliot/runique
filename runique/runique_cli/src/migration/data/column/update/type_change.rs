use crate::migration::types::ColumnType;

/// A column whose type changes: not migrated yet, the file says so.
pub(crate) fn type_change(column: &str, from: ColumnType, to: ColumnType) -> String {
    format!(
        "        // WARNING: type change on column '{column}': {from} -> {to}\n        // Manual migration required.\n\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_migration_names_the_column_and_its_two_types_and_runs_nothing() {
        let written = type_change("title", ColumnType::String, ColumnType::Integer);
        assert_eq!(
            written,
            format!(
                "        // WARNING: type change on column 'title': {} -> {}\n        // Manual migration required.\n\n",
                ColumnType::String,
                ColumnType::Integer
            )
        );
        assert!(
            written
                .lines()
                .all(|line| line.is_empty() || line.trim_start().starts_with("//"))
        );
    }
}
