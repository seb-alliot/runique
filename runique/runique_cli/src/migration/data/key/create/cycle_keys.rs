use crate::migration::{
    data::{by_manager, key::render_fk_create, unless_sqlite},
    types::ParsedFk,
};

/// The keys that close an FK cycle, as (their table, key): added once the
/// table they point to exists, except under SQLite, which took them inline.
pub(crate) fn cycle_keys(keys: &[(&str, &ParsedFk)]) -> String {
    let keys: String = keys
        .iter()
        .map(|(from_table, key)| {
            by_manager(
                "create_foreign_key",
                &render_fk_create(from_table, key, "                    "),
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
    fn the_keys_of_a_cycle_are_added_one_after_the_other_off_sqlite() {
        let key = sample_key();
        let written = cycle_keys(&[("books", &key), ("notes", &key)]);
        assert_eq!(
            written,
            format!(
                "        if {NOT_SQLITE} {{\n{}{}        }}\n",
                "            manager\n                .create_foreign_key(\n                    ForeignKey::create()\n                        .name(\"books_author_id_authors_fkey\")\n                        .from(Alias::new(\"books\"), Alias::new(\"author_id\"))\n                        .to(Alias::new(\"authors\"), Alias::new(\"id\"))\n                        .on_delete(ForeignKeyAction::Cascade)\n                        .on_update(ForeignKeyAction::NoAction)\n                        .to_owned(),\n                )\n                .await?;\n",
                "            manager\n                .create_foreign_key(\n                    ForeignKey::create()\n                        .name(\"notes_author_id_authors_fkey\")\n                        .from(Alias::new(\"notes\"), Alias::new(\"author_id\"))\n                        .to(Alias::new(\"authors\"), Alias::new(\"id\"))\n                        .on_delete(ForeignKeyAction::Cascade)\n                        .on_update(ForeignKeyAction::NoAction)\n                        .to_owned(),\n                )\n                .await?;\n",
            )
        );
    }
}
