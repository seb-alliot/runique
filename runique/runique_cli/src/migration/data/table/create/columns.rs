use crate::migration::{
    data::{
        column::render_column_def,
        key::{fk_constraint_name, statement},
        primary_key,
        table::rename::{RenameTable, name_at},
    },
    orchestrator::instruction::File,
    types::ParsedSchema,
};

/// The columns of a CREATE TABLE, primary key included. A key keeps its
/// name and points to the name its target has once the tables are `renamed`.
pub(super) fn columns(schema: &ParsedSchema, renamed: &[RenameTable], file: File) -> String {
    let mut cols = String::new();

    if let Some(ref pk) = schema.primary_key {
        cols.push_str(&format!("{}\n", primary_key::write(pk)));
    }

    for col in schema.columns.iter().filter(|c| !c.ignored) {
        cols.push_str(&format!(
            "                    .col({})\n",
            render_column_def(col, file)
        ));
    }

    // SQLite cannot add FK constraints to an existing table (no ALTER TABLE ADD CONSTRAINT),
    // so for SQLite the FKs are declared INLINE here instead of in the relations migration.
    if matches!(file, File::Migration) {
        for fk in &schema.foreign_keys {
            let name = fk_constraint_name(&schema.table_name, &fk.from_column, &fk.to_table);
            cols.push_str(&format!(
                "                    .foreign_key(\n{}\n                    )\n",
                statement(
                    &name,
                    &schema.table_name,
                    fk,
                    &name_at(renamed, &fk.to_table),
                    "                        "
                )
            ));
        }
    }

    cols
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::sample_key;

    #[test]
    fn a_key_written_with_its_table_is_inside_the_create() {
        let schema = ParsedSchema {
            table_name: "books".into(),
            foreign_keys: vec![sample_key()],
            ..Default::default()
        };
        assert_eq!(
            columns(&schema, &[], File::Migration),
            "                    .foreign_key(\n                        ForeignKey::create()\n                            .name(\"books_author_id_authors_fkey\")\n                            .from(Alias::new(\"books\"), Alias::new(\"author_id\"))\n                            .to(Alias::new(\"authors\"), Alias::new(\"id\"))\n                            .on_delete(ForeignKeyAction::Cascade)\n                            .on_update(ForeignKeyAction::NoAction)\n                    )\n"
        );
        assert_eq!(columns(&schema, &[], File::Snapshot), "");
    }
}
