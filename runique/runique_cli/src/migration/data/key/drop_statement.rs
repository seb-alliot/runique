/// `ForeignKey::drop()…` for the key `name` of `table`: each line indented
/// by `indent`, without its `.to_owned()`.
pub(super) fn drop_statement(table: &str, name: &str, indent: &str) -> String {
    format!(
        "{indent}ForeignKey::drop()\n{indent}    .table(Alias::new(\"{table}\"))\n{indent}    .name(\"{name}\")"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_dropped_by_its_table_and_its_name() {
        assert_eq!(
            drop_statement("books", "k", "  "),
            "  ForeignKey::drop()\n      .table(Alias::new(\"books\"))\n      .name(\"k\")"
        );
    }
}
