use crate::migration::data::alter_table;

/// `ALTER TABLE … RENAME COLUMN` is portable (PG / MySQL 8+ / SQLite 3.25+).
pub(crate) fn write(table: &str, from: &str, to: &str) -> String {
    let change = format!("rename_column(Alias::new(\"{from}\"), Alias::new(\"{to}\"))");
    format!("{}\n", alter_table(table, &change, "        "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_column_takes_its_new_name_in_place() {
        assert_eq!(
            write("books", "title", "name"),
            "        manager\n            .alter_table(\n                Table::alter()\n                    .table(Alias::new(\"books\"))\n                    .rename_column(Alias::new(\"title\"), Alias::new(\"name\"))\n                    .to_owned(),\n            )\n            .await?;\n\n"
        );
    }
}
