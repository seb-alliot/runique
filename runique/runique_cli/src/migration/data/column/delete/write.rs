use crate::migration::data::alter_table;

/// The one instruction of an ALTER that loses data.
pub(crate) fn write(table: &str, name: &str) -> String {
    let change = format!("drop_column(Alias::new(\"{name}\"))");
    format!("{}\n", alter_table(table, &change, "        "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_column_is_dropped_from_its_table() {
        assert_eq!(
            write("books", "title"),
            "        manager\n            .alter_table(\n                Table::alter()\n                    .table(Alias::new(\"books\"))\n                    .drop_column(Alias::new(\"title\"))\n                    .to_owned(),\n            )\n            .await?;\n\n"
        );
    }
}
