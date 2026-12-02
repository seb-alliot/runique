//! The builder of a migration: one method per case, an action then its
//! object, as in `instruction`. Called in any order, each case is put where
//! it runs, and `down` is `up` read backwards.
//!
//! ```rust,ignore
//! BuilderPlan::plan(storage)
//!     .rename_column("books", "genre", "style")
//!     .delete_column("books", &former)   // put last, whatever the order of the calls
//!     .create_enum_value("genre", "Essai")
//!     .build()
//! ```
//!
//! A migration planned for the way a database keeps its enums holds what
//! there is to run on it and nothing else (`Instruction::runs_on`).
use super::{
    instruction::{Create, Delete, Direction, File, Instruction, Modify, Rename, body},
    wrap_in_file,
};
use crate::migration::data::{
    enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
    enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
};
use crate::migration::types::{
    ColumnType, EnumPlace, EnumStorage, ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema,
};

pub(super) struct BuilderPlan {
    storage: Option<EnumStorage>,
    instructions: Vec<Instruction>,
    guard: String,
    when_nothing_runs: String,
}

impl BuilderPlan {
    /// A migration written for a database that keeps its enums as
    /// `storage`, the project's.
    pub(super) fn plan(storage: EnumStorage) -> Self {
        Self::with(Some(storage))
    }

    /// A migration that holds every case, for a file that is not written
    /// for an engine: what differs between engines is then told apart when
    /// the migration runs.
    pub(super) fn for_every_engine() -> Self {
        Self::with(None)
    }

    fn with(storage: Option<EnumStorage>) -> Self {
        Self {
            storage,
            instructions: Vec::new(),
            guard: String::new(),
            when_nothing_runs: String::new(),
        }
    }

    fn case(&mut self, instruction: Instruction) -> &mut Self {
        self.instructions.push(instruction);
        self
    }

    // ── Create ──────────────────────────────────────────────────────────────

    pub(super) fn create_table(
        &mut self,
        schema: &ParsedSchema,
        forward: &[&ParsedFk],
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Table {
            schema: schema.clone(),
            forward: forward.iter().map(|key| (*key).clone()).collect(),
            file,
        }))
    }

    pub(super) fn create_column(&mut self, table: &str, column: &ParsedColumn) -> &mut Self {
        self.case(Instruction::Create(Create::Column {
            table: table.to_string(),
            column: column.clone(),
        }))
    }

    pub(super) fn create_key(
        &mut self,
        table: &str,
        name: String,
        key: &ParsedFk,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Key {
            table: table.to_string(),
            name,
            key: key.clone(),
            file,
        }))
    }

    pub(super) fn create_cycle_keys(&mut self, keys: &[(&str, &ParsedFk)]) -> &mut Self {
        self.case(Instruction::Create(Create::CycleKeys { keys: owned(keys) }))
    }

    /// `named_for`: the table name the index is named for.
    pub(super) fn create_index(
        &mut self,
        table: &str,
        named_for: &str,
        index: &ParsedIndex,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Create(Create::Index {
            table: table.to_string(),
            named_for: named_for.to_string(),
            index: index.clone(),
            file,
        }))
    }

    pub(super) fn create_enum_type(&mut self, name: &str, values: &[String]) -> &mut Self {
        self.case(Instruction::Create(Create::EnumType(CreateEnumType {
            name: name.to_string(),
            values: values.to_vec(),
        })))
    }

    pub(super) fn create_enum_value(&mut self, enum_name: &str, value: &str) -> &mut Self {
        self.case(Instruction::Create(Create::EnumValue(CreateEnumValue {
            enum_name: enum_name.to_string(),
            value: value.to_string(),
        })))
    }

    // ── Delete ──────────────────────────────────────────────────────────────

    pub(super) fn delete_table(&mut self, name: &str, if_exists: bool) -> &mut Self {
        self.case(Instruction::Delete(Delete::Table {
            name: name.to_string(),
            if_exists,
        }))
    }

    pub(super) fn delete_column(&mut self, table: &str, column: &ParsedColumn) -> &mut Self {
        self.case(Instruction::Delete(Delete::Column {
            table: table.to_string(),
            column: column.clone(),
        }))
    }

    pub(super) fn delete_key(
        &mut self,
        table: &str,
        name: String,
        key: &ParsedFk,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::Key {
            table: table.to_string(),
            name,
            key: key.clone(),
            file,
        }))
    }

    pub(super) fn delete_cycle_keys(&mut self, keys: &[(&str, &ParsedFk)]) -> &mut Self {
        self.case(Instruction::Delete(Delete::CycleKeys { keys: owned(keys) }))
    }

    /// `named_for`: the table name the index is named for.
    pub(super) fn delete_index(
        &mut self,
        table: &str,
        named_for: &str,
        index: &ParsedIndex,
        file: File,
    ) -> &mut Self {
        self.case(Instruction::Delete(Delete::Index {
            table: table.to_string(),
            named_for: named_for.to_string(),
            index: index.clone(),
            file,
        }))
    }

    pub(super) fn delete_enum_type(&mut self, name: &str, values: &[String]) -> &mut Self {
        self.case(Instruction::Delete(Delete::EnumType(DeleteEnumType {
            name: name.to_string(),
            values: values.to_vec(),
        })))
    }

    pub(super) fn delete_enum_value(&mut self, enum_name: &str, value: &str) -> &mut Self {
        self.case(Instruction::Delete(Delete::EnumValue(DeleteEnumValue {
            enum_name: enum_name.to_string(),
            value: value.to_string(),
        })))
    }

    // ── Modify ──────────────────────────────────────────────────────────────

    pub(super) fn modify_column(
        &mut self,
        table: &str,
        from: &ParsedColumn,
        to: &ParsedColumn,
    ) -> &mut Self {
        self.case(Instruction::Modify(Modify::Column {
            table: table.to_string(),
            from: from.clone(),
            to: to.clone(),
        }))
    }

    pub(super) fn modify_column_type(
        &mut self,
        column: &str,
        from: ColumnType,
        to: ColumnType,
    ) -> &mut Self {
        self.case(Instruction::Modify(Modify::ColumnType {
            column: column.to_string(),
            from,
            to,
        }))
    }

    pub(super) fn modify_enum_column(
        &mut self,
        table: &str,
        from: &ParsedColumn,
        to: &ParsedColumn,
    ) -> &mut Self {
        self.case(Instruction::Modify(Modify::EnumColumn {
            table: table.to_string(),
            from: from.clone(),
            to: to.clone(),
        }))
    }

    // ── Rename ──────────────────────────────────────────────────────────────

    pub(super) fn rename_table(&mut self, from: &str, to: &str) -> &mut Self {
        self.case(Instruction::Rename(Rename::Table {
            from: from.to_string(),
            to: to.to_string(),
        }))
    }

    pub(super) fn rename_column(&mut self, table: &str, from: &str, to: &str) -> &mut Self {
        self.case(Instruction::Rename(Rename::Column {
            table: table.to_string(),
            from: from.to_string(),
            to: to.to_string(),
        }))
    }

    /// `from` and `to`: the (table, target) names the key is named for,
    /// before and after. `target`: the name its target has at that moment.
    pub(super) fn rename_key(
        &mut self,
        table: &str,
        from: (&str, &str),
        to: (&str, &str),
        key: &ParsedFk,
        target: &str,
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Key {
            table: table.to_string(),
            from: (from.0.to_string(), from.1.to_string()),
            to: (to.0.to_string(), to.1.to_string()),
            key: key.clone(),
            target: target.to_string(),
        }))
    }

    /// `from` and `to`: the index, and the table name it is named for.
    pub(super) fn rename_index(
        &mut self,
        table: &str,
        from: (&ParsedIndex, &str),
        to: (&ParsedIndex, &str),
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::Index {
            table: table.to_string(),
            from: (from.0.clone(), from.1.to_string()),
            to: (to.0.clone(), to.1.to_string()),
        }))
    }

    pub(super) fn rename_enum_type(&mut self, from: &str, to: &str) -> &mut Self {
        self.case(Instruction::Rename(Rename::EnumType(RenameEnumType {
            from: from.to_string(),
            to: to.to_string(),
        })))
    }

    /// Once for the enum: `places` are every column that uses it.
    pub(super) fn rename_enum_value(
        &mut self,
        enum_name: &str,
        from: &str,
        to: &str,
        places: &[EnumPlace],
    ) -> &mut Self {
        self.case(Instruction::Rename(Rename::EnumValue(RenameEnumValue {
            enum_name: enum_name.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            places: places.to_vec(),
        })))
    }

    // ── What surrounds the cases ────────────────────────────────────────────

    /// What both `up` and `down` start with, before any case: a check that
    /// stops the migration while nothing is changed yet.
    pub(super) fn guard(&mut self, check: String) -> &mut Self {
        self.guard = check;
        self
    }

    /// What `up` holds when no case has anything to run on the engine: a
    /// note, the migration being still written for what applying it records.
    pub(super) fn when_nothing_runs(&mut self, note: String) -> &mut Self {
        self.when_nothing_runs = note;
        self
    }

    /// The cases of `up`, each where it runs.
    pub(super) fn up(&self) -> String {
        body(&self.instructions, Direction::Up, self.storage)
    }

    /// The way back: `up` read backwards, each case replaced by its inverse.
    pub(super) fn down(&self) -> String {
        body(&self.instructions, Direction::Down, self.storage)
    }

    /// The migration file.
    pub(super) fn build(&self) -> String {
        let up = self.up();
        let up = if up.is_empty() {
            &self.when_nothing_runs
        } else {
            &up
        };
        wrap_in_file(
            &format!("{}{up}", self.guard),
            &format!("{}{}", self.guard, self.down()),
        )
    }
}

/// The keys of a cycle, each with the table it starts from, as an
/// instruction holds them.
fn owned(keys: &[(&str, &ParsedFk)]) -> Vec<(String, ParsedFk)> {
    keys.iter()
        .map(|(table, key)| (table.to_string(), (*key).clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{super::instruction::write, *};
    use crate::migration::types::FkAction;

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
            on_delete: FkAction::Cascade,
            on_update: FkAction::NoAction,
        }
    }

    fn index(name: &str) -> ParsedIndex {
        ParsedIndex {
            name: name.into(),
            columns: vec!["title".into()],
            unique: false,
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
        let forward = [&fk];
        let cycle = [("books", &fk)];
        let values = vec!["Roman".to_string(), "Policier".to_string()];
        let places = vec![EnumPlace {
            table: "books".into(),
            column: "genre".into(),
        }];
        let name = || "books_author_id_authors_fkey".to_string();

        macro_rules! same {
            ($method:ident($($arg:expr),*), $instruction:expr) => {{
                let mut builder = BuilderPlan::for_every_engine();
                builder.$method($($arg),*);
                let written = write(&$instruction);
                assert!(!written.is_empty(), stringify!($method));
                assert_eq!(builder.up(), written, stringify!($method));
            }};
        }

        same!(
            create_table(&schema, &forward, File::Migration),
            Instruction::Create(Create::Table {
                schema: schema.clone(),
                forward: vec![fk.clone()],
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
                file: File::Migration
            })
        );
        same!(
            create_cycle_keys(&cycle),
            Instruction::Create(Create::CycleKeys {
                keys: owned(&cycle)
            })
        );
        same!(
            create_index("library", "books", &by_title, File::Migration),
            Instruction::Create(Create::Index {
                table: "library".into(),
                named_for: "books".into(),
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
        same!(
            create_enum_value("genre", "Essai"),
            Instruction::Create(Create::EnumValue(CreateEnumValue {
                enum_name: "genre".into(),
                value: "Essai".into()
            }))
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
            delete_key("books", name(), &fk, File::Migration),
            Instruction::Delete(Delete::Key {
                table: "books".into(),
                name: name(),
                key: fk.clone(),
                file: File::Migration
            })
        );
        same!(
            delete_cycle_keys(&cycle),
            Instruction::Delete(Delete::CycleKeys {
                keys: owned(&cycle)
            })
        );
        same!(
            delete_index("library", "books", &by_title, File::Migration),
            Instruction::Delete(Delete::Index {
                table: "library".into(),
                named_for: "books".into(),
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
            delete_enum_value("genre", "Essai"),
            Instruction::Delete(Delete::EnumValue(DeleteEnumValue {
                enum_name: "genre".into(),
                value: "Essai".into()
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
            modify_column_type("title", ColumnType::String, ColumnType::Integer),
            Instruction::Modify(Modify::ColumnType {
                column: "title".into(),
                from: ColumnType::String,
                to: ColumnType::Integer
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
                ("books", "authors"),
                ("library", "writers"),
                &fk,
                "authors"
            ),
            Instruction::Rename(Rename::Key {
                table: "library".into(),
                from: ("books".into(), "authors".into()),
                to: ("library".into(), "writers".into()),
                key: fk.clone(),
                target: "authors".into()
            })
        );
        same!(
            rename_index("library", (&by_title, "books"), (&by_name, "library")),
            Instruction::Rename(Rename::Index {
                table: "library".into(),
                from: (by_title.clone(), "books".into()),
                to: (by_name.clone(), "library".into())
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
        let mut plan = BuilderPlan::for_every_engine();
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
        let mut plan = BuilderPlan::for_every_engine();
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

    // Planned for the way a database keeps its enums, the migration holds
    // what there is to run on it; for every engine, all of it.
    #[test]
    fn a_plan_for_an_engine_holds_what_that_engine_runs() {
        let values = vec!["Roman".to_string()];
        fn fill(plan: &mut BuilderPlan, values: &[String]) {
            plan.create_enum_type("genre", values).rename_enum_value(
                "genre",
                "Roman",
                "Novel",
                &[],
            );
        }
        let holds = |text: &str| {
            (
                text.contains("create_enum_type"),
                text.contains("rename_enum_value"),
            )
        };

        let mut every = BuilderPlan::for_every_engine();
        fill(&mut every, &values);
        assert_eq!(holds(&every.up()), (true, true));

        let mut postgres = BuilderPlan::plan(EnumStorage::Database);
        fill(&mut postgres, &values);
        assert_eq!(holds(&postgres.up()), (true, true));

        let mut text = BuilderPlan::plan(EnumStorage::Text);
        fill(&mut text, &values);
        assert_eq!(holds(&text.up()), (false, true));
        // The way back is filtered too: no type to drop there.
        assert!(!text.down().contains("drop_enum_type"));
        assert!(postgres.down().contains("drop_enum_type"));
    }

    // The guard opens both bodies, before any case.
    #[test]
    fn the_guard_opens_both_bodies() {
        let fresh = column("fresh");
        let mut plan = BuilderPlan::for_every_engine();
        plan.create_column("books", &fresh)
            .guard("        // CHECK FIRST\n".to_string());
        let file = plan.build();
        let (up, down) = file.split_once("async fn down").unwrap();

        assert!(at(up, "// CHECK FIRST") < at(up, "add_column"), "{up}");
        assert!(
            at(down, "// CHECK FIRST") < at(down, "drop_column"),
            "{down}"
        );
        assert_eq!(file.matches("// CHECK FIRST").count(), 2);
    }

    // The note stands in for `up` only when nothing runs there.
    #[test]
    fn the_note_is_written_only_when_nothing_runs() {
        let values = vec!["Roman".to_string()];
        let note = || "        // NOTHING HERE\n".to_string();

        let mut nothing = BuilderPlan::plan(EnumStorage::Text);
        nothing
            .create_enum_type("genre", &values)
            .when_nothing_runs(note());
        let file = nothing.build();
        assert!(file.contains("// NOTHING HERE"), "{file}");
        assert!(file.contains("_manager: &SchemaManager"), "{file}");

        let mut something = BuilderPlan::plan(EnumStorage::Database);
        something
            .create_enum_type("genre", &values)
            .when_nothing_runs(note());
        let file = something.build();
        assert!(!file.contains("// NOTHING HERE"), "{file}");
        assert!(file.contains("create_enum_type"), "{file}");

        // Without a note, a migration where nothing runs is still a file.
        let mut silent = BuilderPlan::plan(EnumStorage::Text);
        silent.create_enum_type("genre", &values);
        let file = silent.build();
        assert!(file.contains("async fn up(&self, _manager"), "{file}");
    }
}
