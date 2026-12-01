use crate::migration::data::by_manager;

/// `Table::rename()` from `from` to `to`.
pub(crate) fn write(from: &str, to: &str) -> String {
    let statement = format!(
        "                Table::rename()\n                    .table(Alias::new(\"{from}\"), Alias::new(\"{to}\"))"
    );
    format!("{}\n", by_manager("rename_table", &statement, "        "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_takes_its_new_name() {
        assert_eq!(
            write("books", "library"),
            "        manager\n            .rename_table(\n                Table::rename()\n                    .table(Alias::new(\"books\"), Alias::new(\"library\"))\n                    .to_owned(),\n            )\n            .await?;\n\n"
        );
    }
}
