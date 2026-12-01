use super::by_manager;

/// One `change` to the existing table `table`, written at `indent`.
pub(crate) fn alter_table(table: &str, change: &str, indent: &str) -> String {
    by_manager(
        "alter_table",
        &format!(
            "{indent}        Table::alter()\n{indent}            .table(Alias::new(\"{table}\"))\n{indent}            .{change}"
        ),
        indent,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_one_alter_of_its_table() {
        assert_eq!(
            alter_table("books", "CHANGE", "        "),
            "        manager\n            .alter_table(\n                Table::alter()\n                    .table(Alias::new(\"books\"))\n                    .CHANGE\n                    .to_owned(),\n            )\n            .await?;\n"
        );
    }
}
