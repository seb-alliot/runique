use crate::migration::{
    data::{
        by_manager,
        key::{drop_statement, fk_constraint_name},
        unless_sqlite,
    },
    types::ParsedFk,
};

/// The keys that close an FK cycle, as (their table, key): removed before
/// the table they point to, except under SQLite, where they go with theirs.
pub(crate) fn cycle_keys(keys: &[(&str, &ParsedFk)]) -> String {
    let keys: String = keys
        .iter()
        .map(|(from_table, key)| {
            let name = fk_constraint_name(from_table, &key.from_column, &key.to_table);
            by_manager(
                "drop_foreign_key",
                &drop_statement(from_table, &name, "                    "),
                "            ",
            )
        })
        .collect();
    unless_sqlite(&keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::{NOT_SQLITE, key::sample_key};

    #[test]
    fn the_keys_of_a_cycle_are_removed_by_their_names_off_sqlite() {
        let key = sample_key();
        assert_eq!(
            cycle_keys(&[("books", &key)]),
            format!(
                "        if {NOT_SQLITE} {{\n{}        }}\n",
                "            manager\n                .drop_foreign_key(\n                    ForeignKey::drop()\n                        .table(Alias::new(\"books\"))\n                        .name(\"books_author_id_authors_fkey\")\n                        .to_owned(),\n                )\n                .await?;\n",
            )
        );
    }
}
