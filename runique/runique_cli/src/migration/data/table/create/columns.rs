use crate::migration::{
    data::{
        column::render_column_def,
        key::{fk_constraint_name, statement},
        primary_key,
        table::rename::{RenameTable, name_at},
    },
    orchestrator::instruction::File,
    types::{ParsedFk, ParsedSchema},
};

/// The columns of a CREATE TABLE, primary key included. A key keeps its
/// name and points to the name its target has once the tables are `renamed`;
/// those of `forward` are left to the caller.
pub(super) fn columns(
    schema: &ParsedSchema,
    forward: &[&ParsedFk],
    renamed: &[RenameTable],
    file: File,
) -> String {
    let mut cols = String::new();

    if let Some(ref pk) = schema.primary_key {
        let given = schema
            .foreign_keys
            .iter()
            .any(|fk| fk.from_column == pk.name);
        cols.push_str(&format!("{}\n", primary_key::write(pk, given)));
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
        for fk in schema
            .foreign_keys
            .iter()
            .filter(|fk| !forward.contains(fk))
        {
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
    use crate::migration::{
        data::key::sample_key,
        types::{ColumnType, ParsedColumn},
    };

    #[test]
    fn a_key_written_with_its_table_is_inside_the_create() {
        let schema = ParsedSchema {
            table_name: "books".into(),
            foreign_keys: vec![sample_key()],
            ..Default::default()
        };
        assert_eq!(
            columns(&schema, &[], &[], File::Migration),
            "                    .foreign_key(\n                        ForeignKey::create()\n                            .name(\"books_author_id_authors_fkey\")\n                            .from(Alias::new(\"books\"), Alias::new(\"author_id\"))\n                            .to(Alias::new(\"authors\"), Alias::new(\"id\"))\n                            .on_delete(ForeignKeyAction::Cascade)\n                            .on_update(ForeignKeyAction::NoAction)\n                    )\n"
        );
        assert_eq!(columns(&schema, &[], &[], File::Snapshot), "");
    }

    // The key of another row is never counted, even when its foreign key is
    // left to the caller.
    #[test]
    fn a_primary_key_that_is_a_foreign_key_is_not_counted() {
        let key = sample_key();
        let schema = |foreign_keys| ParsedSchema {
            table_name: "books".into(),
            primary_key: Some(ParsedColumn {
                name: key.from_column.clone(),
                col_type: ColumnType::Integer,
                ..Default::default()
            }),
            foreign_keys,
            ..Default::default()
        };
        let counted = |schema: &ParsedSchema, forward: &[&ParsedFk], file| {
            columns(schema, forward, &[], file).contains(".auto_increment()")
        };
        let given = schema(vec![key.clone()]);
        assert!(!counted(&given, &[], File::Migration));
        assert!(!counted(&given, &[&key], File::Migration));
        assert!(!counted(&given, &[], File::Snapshot));
        assert!(counted(&schema(Vec::new()), &[], File::Migration));
    }
}
