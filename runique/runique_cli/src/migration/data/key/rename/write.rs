use crate::migration::{
    data::{
        key::{fk_constraint_name, statement},
        runtime_call_lines,
    },
    types::ParsedFk,
};

/// The key `fk` of `table` takes the name of `named_for`'s tables in place of
/// `old_name`. It points to `target`, the name its target has at that moment.
pub(crate) fn write(
    table: &str,
    old_name: &str,
    named_for: (&str, &str),
    fk: &ParsedFk,
    target: &str,
) -> String {
    let new_name = fk_constraint_name(named_for.0, &fk.from_column, named_for.1);
    runtime_call_lines(
        "rename_foreign_key",
        &[
            format!("            \"{table}\""),
            format!("            \"{old_name}\""),
            format!(
                "{}\n                .to_owned()",
                statement(&new_name, table, fk, target, "            ")
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::sample_key;

    #[test]
    fn the_key_takes_the_name_of_its_tables_as_they_are_called_now() {
        assert_eq!(
            write(
                "works",
                "books_author_id_authors_fkey",
                ("works", "writers"),
                &sample_key(),
                "writers"
            ),
            "        runique_cli::migration::runtime::rename_foreign_key(\n            manager,\n            \"works\",\n            \"books_author_id_authors_fkey\",\n            ForeignKey::create()\n                .name(\"works_author_id_writers_fkey\")\n                .from(Alias::new(\"works\"), Alias::new(\"author_id\"))\n                .to(Alias::new(\"writers\"), Alias::new(\"id\"))\n                .on_delete(ForeignKeyAction::Cascade)\n                .on_update(ForeignKeyAction::NoAction)\n                .to_owned(),\n        )\n        .await?;\n\n"
        );
    }
}
