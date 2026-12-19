use crate::migration::{
    orchestrator::instruction::File,
    types::{ColumnType, ParsedColumn},
};

/// The default of the column, as `.default(...)`; nothing when it has none.
/// In a migration, the one of a text, a blob or a JSON goes through the
/// `runtime`; a snapshot keeps the value as it is.
pub(super) fn default_of(column: &ParsedColumn, file: File) -> String {
    if column.has_default_now {
        return ".default(Expr::current_timestamp())".to_string();
    }
    let Some(value) = &column.default_value else {
        return String::new();
    };
    match (file, column.col_type) {
        (
            File::Migration,
            ColumnType::Text | ColumnType::Blob | ColumnType::Json | ColumnType::JsonBinary,
        ) if column.enum_string_values.is_empty() => {
            format!(".default(runique_cli::migration::runtime::text_default(manager, {value}))")
        }
        _ => format!(".default({value})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_migration_asks_the_runtime_and_for_a_long_text_alone() {
        let column = |col_type: ColumnType| ParsedColumn {
            col_type,
            default_value: Some("\"none\"".into()),
            ..ParsedColumn::default()
        };
        let asked = ".default(runique_cli::migration::runtime::text_default(manager, \"none\"))";
        for col_type in [ColumnType::Text, ColumnType::Blob, ColumnType::Json] {
            assert_eq!(default_of(&column(col_type), File::Migration), asked);
            assert_eq!(
                default_of(&column(col_type), File::Snapshot),
                ".default(\"none\")"
            );
        }
        assert_eq!(
            default_of(&column(ColumnType::String), File::Migration),
            ".default(\"none\")"
        );
        assert_eq!(default_of(&ParsedColumn::default(), File::Migration), "");
    }
}
