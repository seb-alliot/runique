//! The two bodies of a migration, filled one instruction at a time.
use super::super::{
    instruction::{Instruction, body},
    wrap_in_file,
};
use crate::migration::utils::Direction;

#[derive(Default)]
pub(in crate::migration::orchestrator::treat::build) struct BuilderPlan {
    instructions: Vec<Instruction>,
}

impl BuilderPlan {
    /// A migration that holds every case, whatever the engine: what differs
    /// between engines is told apart when the migration runs.
    pub(in crate::migration::orchestrator::treat::build) fn new() -> Self {
        Self::default()
    }

    pub(super) fn case(&mut self, instruction: Instruction) -> &mut Self {
        self.instructions.push(instruction);
        self
    }

    // ── What surrounds the cases ────────────────────────────────────────────

    /// The cases of `up`, each where it runs.
    pub(in crate::migration::orchestrator::treat::build) fn up(&self) -> String {
        body(&self.instructions, Direction::Up)
    }

    /// The way back: `up` read backwards, each case replaced by its inverse.
    pub(in crate::migration::orchestrator::treat::build) fn down(&self) -> String {
        body(&self.instructions, Direction::Down)
    }

    /// The migration file.
    pub(in crate::migration::orchestrator::treat::build) fn build(&self) -> String {
        wrap_in_file(&self.up(), &self.down())
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::instruction::{Create, Delete, File, Modify, Rename, write};
    use super::*;
    use crate::migration::types::FkAction;
    use crate::migration::{
        data::{
            enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
            enum_value::{
                create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue,
            },
            table::rename::RenameTable,
        },
        types::{EnumPlace, ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema},
    };

    fn column(name: &str) -> ParsedColumn {
        ParsedColumn {
            name: name.into(),
            ..ParsedColumn::default()
        }
    }

    fn key() -> ParsedFk {
        ParsedFk {
            from_column: "author_id".into(),
            to_table: "authors".into(),
            to_column: "id".into(),
            more_columns: Vec::new(),
            on_delete: FkAction::Cascade,
            on_update: FkAction::NoAction,
            name: None,
        }
    }

    fn index(name: &str) -> ParsedIndex {
        ParsedIndex {
            name: name.into(),
            columns: vec!["title".into()],
            unique: false,
            ..ParsedIndex::default()
        }
    }

    /// Where `needle` is in `text`.
    fn at(text: &str, needle: &str) -> usize {
        text.find(needle)
            .unwrap_or_else(|| panic!("{needle} in:\n{text}"))
    }

    // Each method is its case and no other: it writes what the instruction
    // of the same action and object writes, with the same values at the same
    // places. Every action and object of `Instruction` is here: 23 cases,
    // a dropped table in its two forms.
    #[test]
    fn each_method_writes_its_own_case() {
        let (title, summary) = (column("title"), column("summary"));
        let (fk, by_title, by_name) = (key(), index("idx_books_title"), index("idx_library_title"));
        let schema = ParsedSchema {
            table_name: "books".into(),
            columns: vec![title.clone()],
            ..ParsedSchema::default()
        };
        let forward = [fk.clone()];
        let cycle = [("books".to_string(), fk.clone())];
        let values = vec!["Roman".to_string(), "Policier".to_string()];
        let places = vec![EnumPlace {
            table: "books".into(),
            column: "genre".into(),
        }];
        let name = || "books_author_id_authors_fkey".to_string();

        macro_rules! same {
            ($method:ident($($arg:expr),*), $instruction:expr) => {{
                let mut builder = BuilderPlan::new();
                builder.$method($($arg),*);
                let written = write(&$instruction);
                assert!(!written.is_empty(), stringify!($method));
                assert_eq!(builder.up(), written, stringify!($method));
            }};
        }

        let renamed = [RenameTable {
            from: "authors".into(),
            to: "writers".into(),
        }];
        same!(
            create_table(&schema, &forward, &renamed, File::Migration),
            Instruction::Create(Create::Table {
                schema: schema.clone(),
                forward: vec![fk.clone()],
                renamed: renamed.to_vec(),
                file: File::Migration
            })
        );
        same!(
            create_column("books", &title),
            Instruction::Create(Create::Column {
                table: "books".into(),
                column: title.clone()
            })
        );
        same!(
            create_key("books", name(), &fk, File::Migration),
            Instruction::Create(Create::Key {
                table: "books".into(),
                name: name(),
                key: fk.clone(),
                target: "authors".into(),
                file: File::Migration
            })
        );
        same!(
            create_cycle_keys(&cycle),
            Instruction::Create(Create::CycleKeys {
                keys: cycle.to_vec()
            })
        );
        same!(
            create_index("library", &by_title, File::Migration),
            Instruction::Create(Create::Index {
                table: "library".into(),
                index: by_title.clone(),
                file: File::Migration
            })
        );
        same!(
            create_enum_type("genre", &values),
            Instruction::Create(Create::EnumType(CreateEnumType {
                name: "genre".into(),
                values: values.clone()
            }))
        );
        let essai = CreateEnumValue {
            enum_name: "genre".into(),
            value: "Essai".into(),
            ..CreateEnumValue::default()
        };
        same!(
            create_enum_value(&essai),
            Instruction::Create(Create::EnumValue(essai.clone()))
        );
        same!(
            delete_table("books", true),
            Instruction::Delete(Delete::Table {
                name: "books".into(),
                if_exists: true
            })
        );
        same!(
            delete_table("books", false),
            Instruction::Delete(Delete::Table {
                name: "books".into(),
                if_exists: false
            })
        );
        same!(
            delete_column("books", &title),
            Instruction::Delete(Delete::Column {
                table: "books".into(),
                column: title.clone()
            })
        );
        same!(
            delete_key("books", name(), &fk, "writers", File::Migration),
            Instruction::Delete(Delete::Key {
                table: "books".into(),
                name: name(),
                key: fk.clone(),
                target: "writers".into(),
                file: File::Migration
            })
        );
        same!(
            delete_cycle_keys(&cycle),
            Instruction::Delete(Delete::CycleKeys {
                keys: cycle.to_vec()
            })
        );
        same!(
            delete_index("library", &by_title, File::Migration),
            Instruction::Delete(Delete::Index {
                table: "library".into(),
                index: by_title.clone(),
                file: File::Migration
            })
        );
        same!(
            delete_enum_type("genre", &values),
            Instruction::Delete(Delete::EnumType(DeleteEnumType {
                name: "genre".into(),
                values: values.clone()
            }))
        );
        same!(
            delete_enum_value(&DeleteEnumValue {
                enum_name: "genre".into(),
                value: "Essai".into(),
                change_to: None,
                places: places.clone(),
            }),
            Instruction::Delete(Delete::EnumValue(DeleteEnumValue {
                enum_name: "genre".into(),
                value: "Essai".into(),
                change_to: None,
                places: places.clone(),
            }))
        );
        same!(
            modify_column("books", &title, &summary),
            Instruction::Modify(Modify::Column {
                table: "books".into(),
                from: title.clone(),
                to: summary.clone()
            })
        );
        same!(
            modify_enum_column("books", &title, &summary),
            Instruction::Modify(Modify::EnumColumn {
                table: "books".into(),
                from: title.clone(),
                to: summary.clone()
            })
        );
        same!(
            rename_table("books", "library"),
            Instruction::Rename(Rename::Table {
                from: "books".into(),
                to: "library".into()
            })
        );
        same!(
            rename_column("books", "title", "name"),
            Instruction::Rename(Rename::Column {
                table: "books".into(),
                from: "title".into(),
                to: "name".into()
            })
        );
        same!(
            rename_key(
                "library",
                "books_author_id_authors_fkey",
                "library_author_id_writers_fkey",
                &fk,
                "authors"
            ),
            Instruction::Rename(Rename::Key {
                table: "library".into(),
                from: "books_author_id_authors_fkey".into(),
                to: "library_author_id_writers_fkey".into(),
                key: fk.clone(),
                target: "authors".into()
            })
        );
        same!(
            rename_index("library", &by_title, &by_name),
            Instruction::Rename(Rename::Index {
                table: "library".into(),
                from: by_title.clone(),
                to: by_name.clone()
            })
        );
        same!(
            rename_enum_type("genre", "category"),
            Instruction::Rename(Rename::EnumType(RenameEnumType {
                from: "genre".into(),
                to: "category".into()
            }))
        );
        same!(
            rename_enum_value("genre", "Roman", "Novel", &places),
            Instruction::Rename(Rename::EnumValue(RenameEnumValue {
                enum_name: "genre".into(),
                from: "Roman".into(),
                to: "Novel".into(),
                places: places.clone()
            }))
        );
    }

    // Called last first: each case is still put where it runs, what destroys
    // data closing the migration.
    #[test]
    fn the_cases_run_in_their_order_whatever_the_order_of_the_calls() {
        let (former, fresh) = (column("former"), column("fresh"));
        let mut plan = BuilderPlan::new();
        plan.delete_column("books", &former)
            .create_column("books", &fresh)
            .rename_column("books", "title", "name")
            .rename_table("shelf", "books");
        let up = plan.up();

        let (table, renamed, added, dropped) = (
            at(&up, "rename_table"),
            at(&up, "rename_column"),
            at(&up, "add_column"),
            at(&up, "drop_column"),
        );
        assert!(
            table < renamed && renamed < added && added < dropped,
            "{up}"
        );
    }

    // `down` is `up` backwards, each case replaced by its inverse: what was
    // dropped comes back first, the table takes its former name last.
    #[test]
    fn down_is_up_read_backwards() {
        let former = column("former");
        let mut plan = BuilderPlan::new();
        plan.rename_table("shelf", "books")
            .delete_column("books", &former);
        let down = plan.down();

        let back = at(&down, r#".add_column(ColumnDef::new(Alias::new("former"))"#);
        let renamed = at(&down, "rename_table");
        assert!(back < renamed, "{down}");
        assert!(!down.contains("drop_column"), "{down}");
        // The table goes back from its new name to the former one.
        assert!(at(&down, r#"Alias::new("books")"#) < at(&down, r#"Alias::new("shelf")"#));
    }
}
