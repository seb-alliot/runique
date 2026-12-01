use crate::migration::{
    data::{alter_table, column::render_column_def},
    types::ParsedColumn,
};

pub(crate) fn write(table: &str, column: &ParsedColumn) -> String {
    let change = format!("add_column({})", render_column_def(column));
    format!("{}\n", alter_table(table, &change, "        "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::column::sample_column;

    #[test]
    fn the_column_is_added_with_its_whole_definition() {
        let column = sample_column("title");
        assert_eq!(
            write("books", &column),
            format!(
                "        manager\n            .alter_table(\n                Table::alter()\n                    .table(Alias::new(\"books\"))\n                    .add_column({})\n                    .to_owned(),\n            )\n            .await?;\n\n",
                render_column_def(&column)
            )
        );
    }
}
