use crate::migration::types::ParsedFk;

/// `ForeignKey::create()…` for the key `key` of `table` under `name`,
/// pointing to the table `target`: each line indented by `indent`, without
/// its `.to_owned()`. Every key Runique writes is written here.
pub(crate) fn statement(
    name: &str,
    table: &str,
    key: &ParsedFk,
    target: &str,
    indent: &str,
) -> String {
    format!(
        "{indent}ForeignKey::create()\n{indent}    .name(\"{name}\")\n{indent}    .from(Alias::new(\"{table}\"), Alias::new(\"{from}\"))\n{indent}    .to(Alias::new(\"{target}\"), Alias::new(\"{to_column}\"))\n{indent}    .on_delete(ForeignKeyAction::{on_delete:?})\n{indent}    .on_update(ForeignKeyAction::{on_update:?})",
        from = key.from_column,
        to_column = key.to_column,
        on_delete = key.on_delete,
        on_update = key.on_update,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::sample_key;

    #[test]
    fn a_key_is_written_with_its_name_its_two_ends_and_its_two_actions() {
        assert_eq!(
            statement("k", "books", &sample_key(), "writers", "  "),
            "  ForeignKey::create()\n      .name(\"k\")\n      .from(Alias::new(\"books\"), Alias::new(\"author_id\"))\n      .to(Alias::new(\"writers\"), Alias::new(\"id\"))\n      .on_delete(ForeignKeyAction::Cascade)\n      .on_update(ForeignKeyAction::NoAction)"
        );
    }
}
