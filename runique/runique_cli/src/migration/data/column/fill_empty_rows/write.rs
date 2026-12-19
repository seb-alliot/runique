use crate::migration::{
    data::{column::render_column_def, runtime_call_lines, text},
    orchestrator::instruction::File,
    types::ParsedColumn,
};

/// The empty rows of `column` filled, through Runique. The migration says
/// its name, which the value is given under, and the definition of the
/// column, which `migration down` reads to know what it takes.
pub(crate) fn write(table: &str, column: &ParsedColumn) -> String {
    let indent = "            ";
    runtime_call_lines(
        "fill_empty_rows",
        &[
            format!("{indent}self.name()"),
            format!("{indent}{}", text(table)),
            format!(
                "{indent}{}.to_owned()",
                render_column_def(column, File::Migration)
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::column::sample_column;

    #[test]
    fn the_call_names_the_migration_the_table_and_the_column() {
        assert_eq!(
            write("books", &sample_column("title")),
            "        runique_cli::migration::runtime::fill_empty_rows(\n            manager,\n            self.name(),\n            \"books\",\n            ColumnDef::new(Alias::new(\"title\")).string().not_null().to_owned(),\n        )\n        .await?;\n\n"
        );
    }
}
