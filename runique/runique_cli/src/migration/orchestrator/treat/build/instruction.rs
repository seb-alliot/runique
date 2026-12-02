//! Every instruction a migration can hold: an action, then the object it
//! applies to. Four things are asked of an instruction, each by a `match`
//! on the action then on the object:
//!
//! - [`write`]: its text, given to the one function that writes that case;
//! - [`Instruction::order`]: when it runs in `up`;
//! - [`Instruction::inverse`]: what undoes it (in `utils::treat::down`);
//! - [`Instruction::runs_on`]: whether there is anything to run for it, by
//!   the way the database keeps an enum;
//! - [`body`]: a whole `up` or `down`, by its [`Direction`].
//!
//! A `down` is never written on its own: it is the `up` read backwards, each
//! instruction replaced by its inverse.
//!
//! An instruction owns what it acts on: it outlives what it was found in.
use crate::migration::data::{self, key::fk_constraint_name};
use crate::migration::types::{
    ColumnType, EnumPlace, EnumStorage, ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema,
};
use crate::migration::utils::treat::{down, up};

/// Which body of a migration is written.
#[derive(Clone, Copy)]
pub(super) enum Direction {
    Up,
    Down,
}

/// Which file an instruction is written for: a migration, which runs, or a
/// snapshot, which `parser/seaorm.rs` reads back and so keeps to plain
/// statements (keys apart from their table, no check around an index).
#[derive(Clone, Copy)]
pub(crate) enum File {
    Migration,
    Snapshot,
}

/// When an instruction runs in `up`, from first to last. What is in the way
/// goes before the columns change, what depends on them comes after, and
/// what destroys data closes the migration. `down` runs the other way.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Order {
    CreateEnumTypes,
    RenameEnumTypes,
    CreateTable,
    RenameTable,
    RenameIndexes,
    RenameKeys,
    RenameColumns,
    DeleteIndexes,
    DeleteKeys,
    ModifyColumns,
    CreateColumns,
    CreateKeys,
    CreateIndexes,
    CreateCycleKeys,
    RenameEnumValues,
    CreateEnumValues,
    DeleteEnumValues,
    DeleteColumns,
    DeleteTable,
    DeleteEnumTypes,
}

pub(crate) enum Instruction {
    Create(Create),
    Delete(Delete),
    Modify(Modify),
    Rename(Rename),
}

pub(crate) enum Create {
    Table {
        schema: ParsedSchema,
        forward: Vec<ParsedFk>,
        file: File,
    },
    Column {
        table: String,
        column: ParsedColumn,
    },
    Key {
        table: String,
        name: String,
        key: ParsedFk,
        file: File,
    },
    /// Each key with the table it starts from.
    CycleKeys {
        keys: Vec<(String, ParsedFk)>,
    },
    /// `named_for`: the table name the index is named for, the one it has,
    /// had or will have.
    Index {
        table: String,
        named_for: String,
        index: ParsedIndex,
        file: File,
    },
    EnumType {
        name: String,
        values: Vec<String>,
    },
    EnumValue {
        enum_name: String,
        value: String,
    },
}

/// A deletion holds the whole object, not only its name: turned round, it
/// is what creates the object again.
pub(crate) enum Delete {
    Table {
        name: String,
        if_exists: bool,
    },
    Column {
        table: String,
        column: ParsedColumn,
    },
    Key {
        table: String,
        name: String,
        key: ParsedFk,
        file: File,
    },
    /// Each key with the table it starts from.
    CycleKeys {
        keys: Vec<(String, ParsedFk)>,
    },
    /// `named_for`: the table name the index is named for, the one it has,
    /// had or will have.
    Index {
        table: String,
        named_for: String,
        index: ParsedIndex,
        file: File,
    },
    EnumType {
        name: String,
        values: Vec<String>,
    },
    EnumValue {
        enum_name: String,
        value: String,
    },
}

pub(crate) enum Modify {
    Column {
        table: String,
        from: ParsedColumn,
        to: ParsedColumn,
    },
    ColumnType {
        column: String,
        from: ColumnType,
        to: ColumnType,
    },
    EnumColumn {
        table: String,
        from: ParsedColumn,
        to: ParsedColumn,
    },
}

pub(crate) enum Rename {
    Table {
        from: String,
        to: String,
    },
    Column {
        table: String,
        from: String,
        to: String,
    },
    /// `from` and `to`: the (table, target) names the key is named for,
    /// before and after. `target`: the name its target has at that moment.
    Key {
        table: String,
        from: (String, String),
        to: (String, String),
        key: ParsedFk,
        target: String,
    },
    /// `from` and `to`: the index, and the table name it is named for.
    Index {
        table: String,
        from: (ParsedIndex, String),
        to: (ParsedIndex, String),
    },
    EnumType {
        from: String,
        to: String,
    },
    /// Once for the enum: `places` are every column that uses it.
    EnumValue {
        enum_name: String,
        from: String,
        to: String,
        places: Vec<EnumPlace>,
    },
}

/// The keys of a cycle the way their writing takes them: each with the name
/// of the table it starts from.
fn borrowed(keys: &[(String, ParsedFk)]) -> Vec<(&str, &ParsedFk)> {
    keys.iter()
        .map(|(table, key)| (table.as_str(), key))
        .collect()
}

/// The table name the MySQL check of a key's own index looks for: none in a
/// snapshot, which never carries that check.
fn guard(named_for: &str, file: File) -> Option<&str> {
    match file {
        File::Migration => Some(named_for),
        File::Snapshot => None,
    }
}

/// The text of one instruction, as it stands in a migration file.
pub(crate) fn write(instruction: &Instruction) -> String {
    match instruction {
        Instruction::Create(what) => match what {
            Create::Table {
                schema,
                forward,
                file,
            } => data::table::create::write(schema, &forward.iter().collect::<Vec<_>>(), *file),
            Create::Column { table, column } => data::column::create::write(table, column),
            Create::Key {
                table,
                name,
                key,
                file,
            } => match file {
                File::Migration => data::key::create::write(table, name, key),
                File::Snapshot => data::key::create::snapshot_key(table, name, key),
            },
            Create::CycleKeys { keys } => data::key::create::cycle_keys(&borrowed(keys)),
            Create::Index {
                table,
                named_for,
                index,
                file,
            } => data::index::create::write(table, guard(named_for, *file), index),
            Create::EnumType { name, values } => data::enum_type::create::write(name, values),
            Create::EnumValue { enum_name, value } => {
                data::enum_value::create::write(enum_name, value)
            }
        },
        Instruction::Delete(what) => match what {
            Delete::Table { name, if_exists } => data::table::delete::write(name, *if_exists),
            Delete::Column { table, column } => data::column::delete::write(table, &column.name),
            Delete::Key {
                table, name, file, ..
            } => match file {
                File::Migration => data::key::delete::write(table, name),
                File::Snapshot => data::key::delete::snapshot_key(table, name),
            },
            Delete::CycleKeys { keys } => data::key::delete::cycle_keys(&borrowed(keys)),
            Delete::Index {
                table,
                named_for,
                index,
                file,
            } => data::index::delete::write(table, guard(named_for, *file), index),
            Delete::EnumType { name, .. } => data::enum_type::delete::write(name),
            Delete::EnumValue { enum_name, value } => {
                data::enum_value::delete::write(enum_name, value)
            }
        },
        Instruction::Modify(what) => match what {
            Modify::Column { table, to, .. } => data::column::update::write(table, to),
            Modify::ColumnType { column, from, to } => {
                data::column::update::type_change(column, *from, *to)
            }
            Modify::EnumColumn { table, from, to } => {
                data::enum_column::update::write(table, from, to)
            }
        },
        Instruction::Rename(what) => match what {
            Rename::Table { from, to } => data::table::rename::write(from, to),
            Rename::Column { table, from, to } => data::column::rename::write(table, from, to),
            Rename::Key {
                table,
                from,
                to,
                key,
                target,
            } => data::key::rename::write(
                table,
                &fk_constraint_name(&from.0, &key.from_column, &from.1),
                (to.0.as_str(), to.1.as_str()),
                key,
                target,
            ),
            Rename::Index { table, from, to } => data::index::rename::write(
                table,
                (&from.0, from.1.as_str()),
                (&to.0, to.1.as_str()),
            ),
            Rename::EnumType { from, to } => data::enum_type::rename::write(from, to),
            Rename::EnumValue {
                enum_name,
                from,
                to,
                places,
            } => data::enum_value::rename::write(enum_name, from, to, places),
        },
    }
}

impl Instruction {
    /// When this instruction runs in `up`: its action and its object say it.
    pub(crate) fn order(&self) -> Order {
        match self {
            Instruction::Create(what) => match what {
                Create::EnumType { .. } => Order::CreateEnumTypes,
                Create::Table { .. } => Order::CreateTable,
                Create::Column { .. } => Order::CreateColumns,
                Create::Key { .. } => Order::CreateKeys,
                Create::Index { .. } => Order::CreateIndexes,
                Create::CycleKeys { .. } => Order::CreateCycleKeys,
                Create::EnumValue { .. } => Order::CreateEnumValues,
            },
            Instruction::Delete(what) => match what {
                Delete::Index { .. } => Order::DeleteIndexes,
                Delete::Key { .. } | Delete::CycleKeys { .. } => Order::DeleteKeys,
                Delete::EnumValue { .. } => Order::DeleteEnumValues,
                Delete::Column { .. } => Order::DeleteColumns,
                Delete::Table { .. } => Order::DeleteTable,
                Delete::EnumType { .. } => Order::DeleteEnumTypes,
            },
            Instruction::Modify(what) => match what {
                Modify::Column { .. } | Modify::ColumnType { .. } | Modify::EnumColumn { .. } => {
                    Order::ModifyColumns
                }
            },
            Instruction::Rename(what) => match what {
                Rename::Table { .. } => Order::RenameTable,
                Rename::Index { .. } => Order::RenameIndexes,
                Rename::Key { .. } => Order::RenameKeys,
                Rename::Column { .. } => Order::RenameColumns,
                Rename::EnumType { .. } => Order::RenameEnumTypes,
                Rename::EnumValue { .. } => Order::RenameEnumValues,
            },
        }
    }

    /// Whether there is anything to run for this instruction on a database
    /// that keeps an enum as `storage`. Kept as an object of its own, an
    /// enum has a type to create, to rename, to give a value to and to drop;
    /// kept as text, only a renamed value has something to write, in the
    /// rows. Everything else runs everywhere.
    pub(super) fn runs_on(&self, storage: EnumStorage) -> bool {
        match storage {
            EnumStorage::Database => true,
            EnumStorage::Text => !matches!(
                self,
                Instruction::Create(Create::EnumType { .. } | Create::EnumValue { .. })
                    | Instruction::Delete(Delete::EnumType { .. })
                    | Instruction::Rename(Rename::EnumType { .. })
            ),
        }
    }
}

/// The instructions of a migration body, one after the other, as given.
pub(crate) fn chain(instructions: &[Instruction]) -> String {
    instructions.iter().map(write).collect()
}

/// A body of a migration, from the instructions of its `up` in any order:
/// the branch its direction names (`utils::treat::up`, `utils::treat::down`), written.
/// With a `storage`, the body holds
/// what a database keeping its enums that way has something to run for and
/// nothing else; without one it holds every instruction, for a file that is
/// not written for an engine.
pub(super) fn body(
    instructions: &[Instruction],
    direction: Direction,
    storage: Option<EnumStorage>,
) -> String {
    let wanted = |instruction: &Instruction| storage.is_none_or(|s| instruction.runs_on(s));
    match direction {
        Direction::Up => up(instructions)
            .into_iter()
            .filter(|instruction| wanted(instruction))
            .map(write)
            .collect(),
        Direction::Down => down(instructions)
            .iter()
            .filter(|instruction| wanted(instruction))
            .map(write)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::FkAction;

    fn column(name: &str, col_type: ColumnType) -> ParsedColumn {
        ParsedColumn {
            name: name.into(),
            col_type,
            ..ParsedColumn::default()
        }
    }

    /// Everything an instruction of each kind is made of.
    struct Data {
        title: ParsedColumn,
        summary: ParsedColumn,
        key: ParsedFk,
        fk_index: ParsedIndex,
        plain_index: ParsedIndex,
        schema: ParsedSchema,
        values: Vec<String>,
        places: Vec<EnumPlace>,
    }

    impl Data {
        fn new() -> Self {
            let title = column("title", ColumnType::String);
            Data {
                schema: ParsedSchema {
                    table_name: "books".into(),
                    columns: vec![title.clone()],
                    ..ParsedSchema::default()
                },
                title,
                summary: column("summary", ColumnType::Integer),
                key: ParsedFk {
                    from_column: "author_id".into(),
                    to_table: "authors".into(),
                    to_column: "id".into(),
                    on_delete: FkAction::Cascade,
                    on_update: FkAction::NoAction,
                },
                fk_index: ParsedIndex {
                    name: "idx_books_author_id".into(),
                    columns: vec!["author_id".into()],
                    unique: false,
                },
                plain_index: ParsedIndex {
                    name: "idx_library_title".into(),
                    columns: vec!["title".into()],
                    unique: true,
                },
                values: vec!["Roman".into(), "Policier".into()],
                places: vec![EnumPlace {
                    table: "books".into(),
                    column: "genre".into(),
                }],
            }
        }
    }

    fn key_name() -> String {
        "books_author_id_authors_fkey".to_string()
    }

    /// One instruction with everything the four questions asked of it must
    /// answer: its text, its place in `up`, its inverse (`None` when nothing
    /// undoes it), and whether a text-column engine has anything to run.
    struct Case {
        name: &'static str,
        instruction: Instruction,
        written: String,
        order: Order,
        inverse: Option<String>,
        on_text_engines: bool,
    }

    fn cases(d: &Data, forward: &[&ParsedFk], cycle: &[(&str, &ParsedFk)]) -> Vec<Case> {
        let (title, summary, key) = (&d.title, &d.summary, &d.key);
        let (fk_index, plain) = (&d.fk_index, &d.plain_index);
        let (values, places) = (&d.values[..], &d.places[..]);
        let owned_cycle = || -> Vec<(String, ParsedFk)> {
            cycle
                .iter()
                .map(|(table, key)| (table.to_string(), (*key).clone()))
                .collect()
        };
        let mut out = Vec::new();
        macro_rules! case {
            ($name:expr, $instruction:expr, $written:expr, $order:expr, $inverse:expr, $text:expr) => {
                out.push(Case {
                    name: $name,
                    instruction: $instruction,
                    written: $written,
                    order: $order,
                    inverse: $inverse,
                    on_text_engines: $text,
                })
            };
        }

        case!(
            "create table",
            Instruction::Create(Create::Table {
                schema: d.schema.clone(),
                forward: forward.iter().map(|key| (*key).clone()).collect(),
                file: File::Migration
            }),
            data::table::create::write(&d.schema, forward, File::Migration),
            Order::CreateTable,
            Some(data::table::delete::write("books", false)),
            true
        );
        case!(
            "create column",
            Instruction::Create(Create::Column {
                table: "books".into(),
                column: title.clone()
            }),
            data::column::create::write("books", title),
            Order::CreateColumns,
            Some(data::column::delete::write("books", "title")),
            true
        );
        case!(
            "create key",
            Instruction::Create(Create::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                file: File::Migration
            }),
            data::key::create::write("books", &key_name(), key),
            Order::CreateKeys,
            Some(data::key::delete::write("books", &key_name())),
            true
        );
        case!(
            "create key in a snapshot",
            Instruction::Create(Create::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                file: File::Snapshot
            }),
            data::key::create::snapshot_key("books", &key_name(), key),
            Order::CreateKeys,
            Some(data::key::delete::snapshot_key("books", &key_name())),
            true
        );
        case!(
            "create cycle keys",
            Instruction::Create(Create::CycleKeys {
                keys: owned_cycle()
            }),
            data::key::create::cycle_keys(cycle),
            Order::CreateCycleKeys,
            Some(data::key::delete::cycle_keys(cycle)),
            true
        );
        case!(
            "create index",
            Instruction::Create(Create::Index {
                table: "library".into(),
                named_for: "books".into(),
                index: fk_index.clone(),
                file: File::Migration
            }),
            data::index::create::write("library", Some("books"), fk_index),
            Order::CreateIndexes,
            Some(data::index::delete::write(
                "library",
                Some("books"),
                fk_index
            )),
            true
        );
        case!(
            "create index in a snapshot",
            Instruction::Create(Create::Index {
                table: "library".into(),
                named_for: "books".into(),
                index: fk_index.clone(),
                file: File::Snapshot
            }),
            data::index::create::write("library", None, fk_index),
            Order::CreateIndexes,
            Some(data::index::delete::write("library", None, fk_index)),
            true
        );
        case!(
            "create enum type",
            Instruction::Create(Create::EnumType {
                name: "genre".into(),
                values: values.to_vec()
            }),
            data::enum_type::create::write("genre", values),
            Order::CreateEnumTypes,
            Some(data::enum_type::delete::write("genre")),
            false
        );
        case!(
            "create enum value",
            Instruction::Create(Create::EnumValue {
                enum_name: "genre".into(),
                value: "Essai".into()
            }),
            data::enum_value::create::write("genre", "Essai"),
            Order::CreateEnumValues,
            None,
            false
        );
        case!(
            "delete table if exists",
            Instruction::Delete(Delete::Table {
                name: "books".into(),
                if_exists: true
            }),
            data::table::delete::write("books", true),
            Order::DeleteTable,
            None,
            true
        );
        case!(
            "delete table",
            Instruction::Delete(Delete::Table {
                name: "books".into(),
                if_exists: false
            }),
            data::table::delete::write("books", false),
            Order::DeleteTable,
            None,
            true
        );
        case!(
            "delete column",
            Instruction::Delete(Delete::Column {
                table: "books".into(),
                column: title.clone()
            }),
            data::column::delete::write("books", "title"),
            Order::DeleteColumns,
            Some(data::column::create::write("books", title)),
            true
        );
        case!(
            "delete key",
            Instruction::Delete(Delete::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                file: File::Migration
            }),
            data::key::delete::write("books", &key_name()),
            Order::DeleteKeys,
            Some(data::key::create::write("books", &key_name(), key)),
            true
        );
        case!(
            "delete key in a snapshot",
            Instruction::Delete(Delete::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                file: File::Snapshot
            }),
            data::key::delete::snapshot_key("books", &key_name()),
            Order::DeleteKeys,
            Some(data::key::create::snapshot_key("books", &key_name(), key)),
            true
        );
        case!(
            "delete cycle keys",
            Instruction::Delete(Delete::CycleKeys {
                keys: owned_cycle()
            }),
            data::key::delete::cycle_keys(cycle),
            Order::DeleteKeys,
            Some(data::key::create::cycle_keys(cycle)),
            true
        );
        case!(
            "delete index",
            Instruction::Delete(Delete::Index {
                table: "library".into(),
                named_for: "books".into(),
                index: fk_index.clone(),
                file: File::Migration
            }),
            data::index::delete::write("library", Some("books"), fk_index),
            Order::DeleteIndexes,
            Some(data::index::create::write(
                "library",
                Some("books"),
                fk_index
            )),
            true
        );
        case!(
            "delete index in a snapshot",
            Instruction::Delete(Delete::Index {
                table: "library".into(),
                named_for: "books".into(),
                index: fk_index.clone(),
                file: File::Snapshot
            }),
            data::index::delete::write("library", None, fk_index),
            Order::DeleteIndexes,
            Some(data::index::create::write("library", None, fk_index)),
            true
        );
        case!(
            "delete enum type",
            Instruction::Delete(Delete::EnumType {
                name: "genre".into(),
                values: values.to_vec()
            }),
            data::enum_type::delete::write("genre"),
            Order::DeleteEnumTypes,
            Some(data::enum_type::create::write("genre", values)),
            false
        );
        case!(
            "delete enum value",
            Instruction::Delete(Delete::EnumValue {
                enum_name: "genre".into(),
                value: "Essai".into()
            }),
            data::enum_value::delete::write("genre", "Essai"),
            Order::DeleteEnumValues,
            Some(data::enum_value::create::write("genre", "Essai")),
            true
        );
        case!(
            "modify column",
            Instruction::Modify(Modify::Column {
                table: "books".into(),
                from: title.clone(),
                to: summary.clone()
            }),
            data::column::update::write("books", summary),
            Order::ModifyColumns,
            Some(data::column::update::write("books", title)),
            true
        );
        case!(
            "modify column type",
            Instruction::Modify(Modify::ColumnType {
                column: "title".into(),
                from: ColumnType::String,
                to: ColumnType::Integer
            }),
            data::column::update::type_change("title", ColumnType::String, ColumnType::Integer),
            Order::ModifyColumns,
            None,
            true
        );
        case!(
            "modify enum column",
            Instruction::Modify(Modify::EnumColumn {
                table: "books".into(),
                from: title.clone(),
                to: summary.clone()
            }),
            data::enum_column::update::write("books", title, summary),
            Order::ModifyColumns,
            Some(data::enum_column::update::write("books", summary, title)),
            true
        );
        case!(
            "rename table",
            Instruction::Rename(Rename::Table {
                from: "books".into(),
                to: "library".into()
            }),
            data::table::rename::write("books", "library"),
            Order::RenameTable,
            Some(data::table::rename::write("library", "books")),
            true
        );
        case!(
            "rename column",
            Instruction::Rename(Rename::Column {
                table: "books".into(),
                from: "title".into(),
                to: "name".into()
            }),
            data::column::rename::write("books", "title", "name"),
            Order::RenameColumns,
            Some(data::column::rename::write("books", "name", "title")),
            true
        );
        case!(
            "rename key",
            Instruction::Rename(Rename::Key {
                table: "library".into(),
                from: ("books".into(), "authors".into()),
                to: ("library".into(), "writers".into()),
                key: key.clone(),
                target: "authors".into()
            }),
            data::key::rename::write(
                "library",
                &fk_constraint_name("books", "author_id", "authors"),
                ("library", "writers"),
                key,
                "authors"
            ),
            Order::RenameKeys,
            Some(data::key::rename::write(
                "library",
                &fk_constraint_name("library", "author_id", "writers"),
                ("books", "authors"),
                key,
                "authors"
            )),
            true
        );
        case!(
            "rename index",
            Instruction::Rename(Rename::Index {
                table: "library".into(),
                from: (fk_index.clone(), "books".into()),
                to: (plain.clone(), "library".into())
            }),
            data::index::rename::write("library", (fk_index, "books"), (plain, "library")),
            Order::RenameIndexes,
            Some(data::index::rename::write(
                "library",
                (plain, "library"),
                (fk_index, "books")
            )),
            true
        );
        case!(
            "rename enum type",
            Instruction::Rename(Rename::EnumType {
                from: "genre".into(),
                to: "category".into()
            }),
            data::enum_type::rename::write("genre", "category"),
            Order::RenameEnumTypes,
            Some(data::enum_type::rename::write("category", "genre")),
            false
        );
        case!(
            "rename enum value",
            Instruction::Rename(Rename::EnumValue {
                enum_name: "genre".into(),
                from: "Roman".into(),
                to: "Novel".into(),
                places: places.to_vec()
            }),
            data::enum_value::rename::write("genre", "Roman", "Novel", places),
            Order::RenameEnumValues,
            Some(data::enum_value::rename::write(
                "genre", "Novel", "Roman", places
            )),
            true
        );
        out
    }

    macro_rules! with_cases {
        (|$cases:ident| $body:block) => {{
            let d = Data::new();
            let forward = [&d.key];
            let cycle = [("books", &d.key)];
            let $cases = cases(&d, &forward, &cycle);
            $body
        }};
    }

    // Every arm of `write`, the two files of a key and of an index included:
    // each case gives the text of the function that writes it, and the texts
    // are all different, so no arm can stand in for another.
    #[test]
    fn every_instruction_is_written_by_its_own_function() {
        with_cases!(|cases| {
            assert_eq!(cases.len(), 28);
            for case in &cases {
                assert!(!case.written.is_empty(), "{}", case.name);
                assert_eq!(write(&case.instruction), case.written, "{}", case.name);
            }
            for (i, a) in cases.iter().enumerate() {
                for b in &cases[i + 1..] {
                    assert_ne!(a.written, b.written, "{} / {}", a.name, b.name);
                }
            }
        });
    }

    // `guard` gives the check of a key's own index to a migration and not to a
    // snapshot: the same index is wrapped in one and plain in the other.
    #[test]
    fn a_snapshot_writes_an_index_without_the_mysql_check() {
        let d = Data::new();
        for (make, name) in [
            (
                (|d: &Data, file| {
                    write(&Instruction::Create(Create::Index {
                        table: "library".into(),
                        named_for: "books".into(),
                        index: d.fk_index.clone(),
                        file,
                    }))
                }) as fn(&Data, File) -> String,
                "create",
            ),
            (
                |d, file| {
                    write(&Instruction::Delete(Delete::Index {
                        table: "library".into(),
                        named_for: "books".into(),
                        index: d.fk_index.clone(),
                        file,
                    }))
                },
                "delete",
            ),
        ] {
            let migration = make(&d, File::Migration);
            let snapshot = make(&d, File::Snapshot);
            assert!(migration.contains("backs_fk"), "{name}: {migration}");
            assert!(!snapshot.contains("backs_fk"), "{name}: {snapshot}");
        }
    }

    // A key in a migration is created whole, in a snapshot as a plain statement.
    #[test]
    fn a_key_is_written_differently_in_a_migration_and_in_a_snapshot() {
        with_cases!(|cases| {
            let text = |name: &str| {
                cases
                    .iter()
                    .find(|case| case.name == name)
                    .unwrap()
                    .written
                    .clone()
            };
            assert_ne!(text("create key"), text("create key in a snapshot"));
            assert_ne!(text("delete key"), text("delete key in a snapshot"));
        });
    }

    // Every arm of `order`.
    #[test]
    fn every_instruction_runs_at_its_place() {
        with_cases!(|cases| {
            for case in &cases {
                assert!(case.instruction.order() == case.order, "{}", case.name);
            }
        });
    }

    #[test]
    fn the_places_of_up_are_in_the_order_of_the_enum() {
        use Order::*;
        let places = [
            CreateEnumTypes,
            RenameEnumTypes,
            CreateTable,
            RenameTable,
            RenameIndexes,
            RenameKeys,
            RenameColumns,
            DeleteIndexes,
            DeleteKeys,
            ModifyColumns,
            CreateColumns,
            CreateKeys,
            CreateIndexes,
            CreateCycleKeys,
            RenameEnumValues,
            CreateEnumValues,
            DeleteEnumValues,
            DeleteColumns,
            DeleteTable,
            DeleteEnumTypes,
        ];
        assert!(places.windows(2).all(|pair| pair[0] < pair[1]));
    }

    // Every arm of `inverse`, by the text of what it gives, and `None` for
    // the three cases nothing undoes.
    #[test]
    fn every_instruction_has_its_inverse() {
        with_cases!(|cases| {
            for case in &cases {
                let inverse = case.instruction.inverse().map(|i| write(&i));
                assert_eq!(inverse, case.inverse, "{}", case.name);
            }
            let without: Vec<&str> = cases
                .iter()
                .filter(|case| case.inverse.is_none())
                .map(|case| case.name)
                .collect();
            assert_eq!(
                without,
                [
                    "create enum value",
                    "delete table if exists",
                    "delete table",
                    "modify column type"
                ]
            );
        });
    }

    // Undone twice, a case that can be undone is itself again.
    #[test]
    fn the_inverse_of_an_inverse_is_the_instruction() {
        with_cases!(|cases| {
            for case in &cases {
                let Some(inverse) = case.instruction.inverse() else {
                    continue;
                };
                // A dropped table and a created value are not undone.
                let Some(again) = inverse.inverse() else {
                    assert!(
                        ["create table", "delete enum value"].contains(&case.name),
                        "{}",
                        case.name
                    );
                    continue;
                };
                assert_eq!(write(&again), case.written, "{}", case.name);
            }
        });
    }

    // Every arm of `runs_on`: an enum kept as an object of the database,
    // everything runs; kept as text, nothing about an enum type, nor a value
    // given to an enum.
    #[test]
    fn an_engine_runs_what_it_has_something_for() {
        with_cases!(|cases| {
            for case in &cases {
                assert!(
                    case.instruction.runs_on(EnumStorage::Database),
                    "{}",
                    case.name
                );
                assert_eq!(
                    case.instruction.runs_on(EnumStorage::Text),
                    case.on_text_engines,
                    "{} as text",
                    case.name
                );
            }
        });
    }

    fn instructions(d: &Data, kinds: &[&str]) -> Vec<Instruction> {
        kinds
            .iter()
            .map(|kind| match *kind {
                "enum type" => Instruction::Create(Create::EnumType {
                    name: "genre".into(),
                    values: d.values.clone(),
                }),
                "enum value" => Instruction::Create(Create::EnumValue {
                    enum_name: "genre".into(),
                    value: "Essai".into(),
                }),
                "rename value" => Instruction::Rename(Rename::EnumValue {
                    enum_name: "genre".into(),
                    from: "Roman".into(),
                    to: "Novel".into(),
                    places: d.places.clone(),
                }),
                "create column" => Instruction::Create(Create::Column {
                    table: "books".into(),
                    column: d.summary.clone(),
                }),
                "delete column" => Instruction::Delete(Delete::Column {
                    table: "books".into(),
                    column: d.title.clone(),
                }),
                "rename column" => Instruction::Rename(Rename::Column {
                    table: "books".into(),
                    from: "title".into(),
                    to: "name".into(),
                }),
                "rename table" => Instruction::Rename(Rename::Table {
                    from: "shelf".into(),
                    to: "books".into(),
                }),
                other => panic!("{other}"),
            })
            .collect()
    }

    // `Up` puts the instructions in their order, whatever the order given;
    // an engine takes out what it has nothing to run for.
    #[test]
    fn up_is_the_instructions_in_their_order_for_an_engine() {
        let d = Data::new();
        let given = instructions(
            &d,
            &[
                "delete column",
                "create column",
                "rename column",
                "rename table",
            ],
        );
        let expected = [
            data::table::rename::write("shelf", "books"),
            data::column::rename::write("books", "title", "name"),
            data::column::create::write("books", &d.summary),
            data::column::delete::write("books", "title"),
        ]
        .concat();
        assert_eq!(body(&given, Direction::Up, None), expected);
        assert_eq!(
            body(&given, Direction::Up, Some(EnumStorage::Database)),
            expected
        );

        let given = instructions(&d, &["rename value", "create column", "enum type"]);
        let all = [
            data::enum_type::create::write("genre", &d.values),
            data::column::create::write("books", &d.summary),
            data::enum_value::rename::write("genre", "Roman", "Novel", &d.places),
        ]
        .concat();
        let on_text = [
            data::column::create::write("books", &d.summary),
            data::enum_value::rename::write("genre", "Roman", "Novel", &d.places),
        ]
        .concat();
        assert_eq!(body(&given, Direction::Up, None), all);
        assert_eq!(
            body(&given, Direction::Up, Some(EnumStorage::Database)),
            all
        );
        assert_eq!(
            body(&given, Direction::Up, Some(EnumStorage::Text)),
            on_text
        );
    }

    // `Down` runs that order backwards, each instruction replaced by its
    // inverse, and leaves out what nothing undoes and what the engine has
    // nothing to run for.
    #[test]
    fn down_is_up_backwards_with_inverses_for_an_engine() {
        let d = Data::new();
        let given = instructions(&d, &["delete column", "rename table"]);
        assert_eq!(
            body(&given, Direction::Down, None),
            [
                data::column::create::write("books", &d.title),
                data::table::rename::write("books", "shelf"),
            ]
            .concat()
        );

        let given = instructions(&d, &["enum type", "rename value", "create column"]);
        let all = [
            data::enum_value::rename::write("genre", "Novel", "Roman", &d.places),
            data::column::delete::write("books", "summary"),
            data::enum_type::delete::write("genre"),
        ]
        .concat();
        let on_text = [
            data::enum_value::rename::write("genre", "Novel", "Roman", &d.places),
            data::column::delete::write("books", "summary"),
        ]
        .concat();
        assert_eq!(body(&given, Direction::Down, None), all);
        assert_eq!(
            body(&given, Direction::Down, Some(EnumStorage::Database)),
            all
        );
        assert_eq!(
            body(&given, Direction::Down, Some(EnumStorage::Text)),
            on_text
        );

        // An added value stays on the way down: nothing undoes it.
        let given = instructions(&d, &["enum value", "create column"]);
        assert_eq!(
            body(&given, Direction::Down, None),
            data::column::delete::write("books", "summary")
        );
        assert_eq!(
            body(&given, Direction::Up, None),
            [
                data::column::create::write("books", &d.summary),
                data::enum_value::create::write("genre", "Essai"),
            ]
            .concat()
        );
    }

    #[test]
    fn a_chain_writes_the_instructions_as_given() {
        let d = Data::new();
        let given = instructions(&d, &["delete column", "rename table"]);
        assert_eq!(
            chain(&given),
            [
                data::column::delete::write("books", "title"),
                data::table::rename::write("shelf", "books")
            ]
            .concat()
        );
        assert_eq!(chain(&[]), "");
    }
}
