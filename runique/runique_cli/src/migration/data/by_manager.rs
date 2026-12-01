/// `statement`, itself written eight columns further than `indent`, run by
/// SeaORM's own `method` of the manager: what no engine needs Runique for.
pub(crate) fn by_manager(method: &str, statement: &str, indent: &str) -> String {
    format!(
        "{indent}manager\n{indent}    .{method}(\n{statement}\n{indent}            .to_owned(),\n{indent}    )\n{indent}    .await?;\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_statement_is_closed_and_awaited_under_the_manager() {
        assert_eq!(
            by_manager("create_foreign_key", "          STATEMENT", "  "),
            "  manager\n      .create_foreign_key(\n          STATEMENT\n              .to_owned(),\n      )\n      .await?;\n"
        );
    }
}
