//! Every instruction a migration can hold: an action, then the object it
//! applies to. Four things are asked of an instruction, each by a `match`
//! on the action then on the object:
//!
//! - [`write`]: its text, given to the one function that writes that case;
//! - [`Instruction::order`]: when it runs in `up`;
//! - [`Instruction::inverse`]: what undoes it;
//! - [`Instruction::runs_on`]: whether there is anything to run for it, by
//!   the way the database keeps an enum;
//! - [`body`]: a whole `up` or `down`, by its [`Direction`].
//!
//! A `down` is never written on its own: it is the `up` read backwards, each
//! instruction replaced by its inverse.
use crate::migration::data::{self, key::fk_constraint_name};
use crate::migration::types::{
    ColumnType, EnumPlace, EnumStorage, ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema,
};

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

pub(super) enum Instruction<'a> {
    Create(Create<'a>),
    Delete(Delete<'a>),
    Modify(Modify<'a>),
    Rename(Rename<'a>),
}

pub(super) enum Create<'a> {
    Table {
        schema: &'a ParsedSchema,
        forward: &'a [&'a ParsedFk],
        file: File,
    },
    Column {
        table: &'a str,
        column: &'a ParsedColumn,
    },
    Key {
        table: &'a str,
        name: String,
        key: &'a ParsedFk,
        file: File,
    },
    CycleKeys {
        keys: &'a [(&'a str, &'a ParsedFk)],
    },
    /// `named_for`: the table name the index is named for, the one it has,
    /// had or will have.
    Index {
        table: &'a str,
        named_for: &'a str,
        index: &'a ParsedIndex,
        file: File,
    },
    EnumType {
        name: &'a str,
        values: &'a [String],
    },
    EnumValue {
        enum_name: &'a str,
        value: &'a str,
    },
}

/// A deletion holds the whole object, not only its name: turned round, it
/// is what creates the object again.
pub(super) enum Delete<'a> {
    Table {
        name: &'a str,
        if_exists: bool,
    },
    Column {
        table: &'a str,
        column: &'a ParsedColumn,
    },
    Key {
        table: &'a str,
        name: String,
        key: &'a ParsedFk,
        file: File,
    },
    CycleKeys {
        keys: &'a [(&'a str, &'a ParsedFk)],
    },
    /// `named_for`: the table name the index is named for, the one it has,
    /// had or will have.
    Index {
        table: &'a str,
        named_for: &'a str,
        index: &'a ParsedIndex,
        file: File,
    },
    EnumType {
        name: &'a str,
        values: &'a [String],
    },
    EnumValue {
        enum_name: &'a str,
        value: &'a str,
    },
}

pub(super) enum Modify<'a> {
    Column {
        table: &'a str,
        from: &'a ParsedColumn,
        to: &'a ParsedColumn,
    },
    ColumnType {
        column: &'a str,
        from: ColumnType,
        to: ColumnType,
    },
    EnumColumn {
        table: &'a str,
        from: &'a ParsedColumn,
        to: &'a ParsedColumn,
    },
}

pub(super) enum Rename<'a> {
    Table {
        from: &'a str,
        to: &'a str,
    },
    Column {
        table: &'a str,
        from: &'a str,
        to: &'a str,
    },
    /// `from` and `to`: the (table, target) names the key is named for,
    /// before and after. `target`: the name its target has at that moment.
    Key {
        table: &'a str,
        from: (&'a str, &'a str),
        to: (&'a str, &'a str),
        key: &'a ParsedFk,
        target: &'a str,
    },
    /// `from` and `to`: the index, and the table name it is named for.
    Index {
        table: &'a str,
        from: (&'a ParsedIndex, &'a str),
        to: (&'a ParsedIndex, &'a str),
    },
    EnumType {
        from: &'a str,
        to: &'a str,
    },
    /// Once for the enum: `places` are every column that uses it.
    EnumValue {
        enum_name: &'a str,
        from: &'a str,
        to: &'a str,
        places: &'a [EnumPlace],
    },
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
pub(super) fn write(instruction: &Instruction<'_>) -> String {
    match instruction {
        Instruction::Create(what) => match what {
            Create::Table {
                schema,
                forward,
                file,
            } => data::table::create::write(schema, forward, *file),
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
            Create::CycleKeys { keys } => data::key::create::cycle_keys(keys),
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
            Delete::CycleKeys { keys } => data::key::delete::cycle_keys(keys),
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
                &fk_constraint_name(from.0, &key.from_column, from.1),
                *to,
                key,
                target,
            ),
            Rename::Index { table, from, to } => data::index::rename::write(table, *from, *to),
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

impl<'a> Instruction<'a> {
    /// When this instruction runs in `up`: its action and its object say it.
    pub(super) fn order(&self) -> Order {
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

    /// What undoes this instruction: what was created is deleted, what was
    /// deleted is created again, and a change or a rename is the same case
    /// with its two values the other way round. `None` when nothing undoes
    /// it.
    pub(super) fn inverse(&self) -> Option<Instruction<'a>> {
        Some(match self {
            Instruction::Create(what) => Instruction::Delete(match *what {
                Create::Table { schema, .. } => Delete::Table {
                    name: &schema.table_name,
                    if_exists: false,
                },
                Create::Column { table, column } => Delete::Column { table, column },
                Create::Key {
                    table,
                    ref name,
                    key,
                    file,
                } => Delete::Key {
                    table,
                    name: name.clone(),
                    key,
                    file,
                },
                Create::CycleKeys { keys } => Delete::CycleKeys { keys },
                Create::Index {
                    table,
                    named_for,
                    index,
                    file,
                } => Delete::Index {
                    table,
                    named_for,
                    index,
                    file,
                },
                Create::EnumType { name, values } => Delete::EnumType { name, values },
                // Postgres cannot take a value out of an enum type.
                Create::EnumValue { .. } => return None,
            }),
            Instruction::Delete(what) => Instruction::Create(match *what {
                // The file that drops a table writes its way back itself,
                // from the table's snapshot.
                Delete::Table { .. } => return None,
                Delete::Column { table, column } => Create::Column { table, column },
                Delete::Key {
                    table,
                    ref name,
                    key,
                    file,
                } => Create::Key {
                    table,
                    name: name.clone(),
                    key,
                    file,
                },
                Delete::CycleKeys { keys } => Create::CycleKeys { keys },
                Delete::Index {
                    table,
                    named_for,
                    index,
                    file,
                } => Create::Index {
                    table,
                    named_for,
                    index,
                    file,
                },
                Delete::EnumType { name, values } => Create::EnumType { name, values },
                Delete::EnumValue { enum_name, value } => Create::EnumValue { enum_name, value },
            }),
            Instruction::Modify(what) => Instruction::Modify(match *what {
                Modify::Column { table, from, to } => Modify::Column {
                    table,
                    from: to,
                    to: from,
                },
                // Not migrated yet: nothing was done, nothing is undone.
                Modify::ColumnType { .. } => return None,
                Modify::EnumColumn { table, from, to } => Modify::EnumColumn {
                    table,
                    from: to,
                    to: from,
                },
            }),
            Instruction::Rename(what) => Instruction::Rename(match *what {
                Rename::Table { from, to } => Rename::Table { from: to, to: from },
                Rename::Column { table, from, to } => Rename::Column {
                    table,
                    from: to,
                    to: from,
                },
                Rename::Key {
                    table,
                    from,
                    to,
                    key,
                    target,
                } => Rename::Key {
                    table,
                    from: to,
                    to: from,
                    key,
                    target,
                },
                Rename::Index { table, from, to } => Rename::Index {
                    table,
                    from: to,
                    to: from,
                },
                Rename::EnumType { from, to } => Rename::EnumType { from: to, to: from },
                Rename::EnumValue {
                    enum_name,
                    from,
                    to,
                    places,
                } => Rename::EnumValue {
                    enum_name,
                    from: to,
                    to: from,
                    places,
                },
            }),
        })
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
pub(super) fn chain(instructions: &[Instruction<'_>]) -> String {
    instructions.iter().map(write).collect()
}

/// A body of a migration, from the instructions of its `up` in any order:
/// `Up` puts them in theirs; `Down` runs that order backwards, each
/// instruction replaced by its inverse. With a `storage`, the body holds
/// what a database keeping its enums that way has something to run for and
/// nothing else; without one it holds every instruction, for a file that is
/// not written for an engine.
pub(super) fn body(
    instructions: &[Instruction<'_>],
    direction: Direction,
    storage: Option<EnumStorage>,
) -> String {
    let wanted = |instruction: &Instruction<'_>| storage.is_none_or(|s| instruction.runs_on(s));
    let mut ordered: Vec<&Instruction<'_>> = instructions.iter().collect();
    // Stable: the instructions of one step keep the order they were given in.
    ordered.sort_by_key(|instruction| instruction.order());
    match direction {
        Direction::Up => ordered
            .into_iter()
            .filter(|instruction| wanted(instruction))
            .map(write)
            .collect(),
        Direction::Down => ordered
            .into_iter()
            .rev()
            .filter_map(|instruction| instruction.inverse())
            .filter(wanted)
            .map(|instruction| write(&instruction))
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

    /// Everything an instruction of each kind borrows from.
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
    struct Case<'a> {
        name: &'static str,
        instruction: Instruction<'a>,
        written: String,
        order: Order,
        inverse: Option<String>,
        on_text_engines: bool,
    }

    fn cases<'a>(
        d: &'a Data,
        forward: &'a [&'a ParsedFk],
        cycle: &'a [(&'a str, &'a ParsedFk)],
    ) -> Vec<Case<'a>> {
        let (title, summary, key) = (&d.title, &d.summary, &d.key);
        let (fk_index, plain) = (&d.fk_index, &d.plain_index);
        let (values, places) = (&d.values[..], &d.places[..]);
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
                schema: &d.schema,
                forward,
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
                table: "books",
                column: title
            }),
            data::column::create::write("books", title),
            Order::CreateColumns,
            Some(data::column::delete::write("books", "title")),
            true
        );
        case!(
            "create key",
            Instruction::Create(Create::Key {
                table: "books",
                name: key_name(),
                key,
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
                table: "books",
                name: key_name(),
                key,
                file: File::Snapshot
            }),
            data::key::create::snapshot_key("books", &key_name(), key),
            Order::CreateKeys,
            Some(data::key::delete::snapshot_key("books", &key_name())),
            true
        );
        case!(
            "create cycle keys",
            Instruction::Create(Create::CycleKeys { keys: cycle }),
            data::key::create::cycle_keys(cycle),
            Order::CreateCycleKeys,
            Some(data::key::delete::cycle_keys(cycle)),
            true
        );
        case!(
            "create index",
            Instruction::Create(Create::Index {
                table: "library",
                named_for: "books",
                index: fk_index,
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
                table: "library",
                named_for: "books",
                index: fk_index,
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
                name: "genre",
                values
            }),
            data::enum_type::create::write("genre", values),
            Order::CreateEnumTypes,
            Some(data::enum_type::delete::write("genre")),
            false
        );
        case!(
            "create enum value",
            Instruction::Create(Create::EnumValue {
                enum_name: "genre",
                value: "Essai"
            }),
            data::enum_value::create::write("genre", "Essai"),
            Order::CreateEnumValues,
            None,
            false
        );
        case!(
            "delete table if exists",
            Instruction::Delete(Delete::Table {
                name: "books",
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
                name: "books",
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
                table: "books",
                column: title
            }),
            data::column::delete::write("books", "title"),
            Order::DeleteColumns,
            Some(data::column::create::write("books", title)),
            true
        );
        case!(
            "delete key",
            Instruction::Delete(Delete::Key {
                table: "books",
                name: key_name(),
                key,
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
                table: "books",
                name: key_name(),
                key,
                file: File::Snapshot
            }),
            data::key::delete::snapshot_key("books", &key_name()),
            Order::DeleteKeys,
            Some(data::key::create::snapshot_key("books", &key_name(), key)),
            true
        );
        case!(
            "delete cycle keys",
            Instruction::Delete(Delete::CycleKeys { keys: cycle }),
            data::key::delete::cycle_keys(cycle),
            Order::DeleteKeys,
            Some(data::key::create::cycle_keys(cycle)),
            true
        );
        case!(
            "delete index",
            Instruction::Delete(Delete::Index {
                table: "library",
                named_for: "books",
                index: fk_index,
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
                table: "library",
                named_for: "books",
                index: fk_index,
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
                name: "genre",
                values
            }),
            data::enum_type::delete::write("genre"),
            Order::DeleteEnumTypes,
            Some(data::enum_type::create::write("genre", values)),
            false
        );
        case!(
            "delete enum value",
            Instruction::Delete(Delete::EnumValue {
                enum_name: "genre",
                value: "Essai"
            }),
            data::enum_value::delete::write("genre", "Essai"),
            Order::DeleteEnumValues,
            Some(data::enum_value::create::write("genre", "Essai")),
            true
        );
        case!(
            "modify column",
            Instruction::Modify(Modify::Column {
                table: "books",
                from: title,
                to: summary
            }),
            data::column::update::write("books", summary),
            Order::ModifyColumns,
            Some(data::column::update::write("books", title)),
            true
        );
        case!(
            "modify column type",
            Instruction::Modify(Modify::ColumnType {
                column: "title",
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
                table: "books",
                from: title,
                to: summary
            }),
            data::enum_column::update::write("books", title, summary),
            Order::ModifyColumns,
            Some(data::enum_column::update::write("books", summary, title)),
            true
        );
        case!(
            "rename table",
            Instruction::Rename(Rename::Table {
                from: "books",
                to: "library"
            }),
            data::table::rename::write("books", "library"),
            Order::RenameTable,
            Some(data::table::rename::write("library", "books")),
            true
        );
        case!(
            "rename column",
            Instruction::Rename(Rename::Column {
                table: "books",
                from: "title",
                to: "name"
            }),
            data::column::rename::write("books", "title", "name"),
            Order::RenameColumns,
            Some(data::column::rename::write("books", "name", "title")),
            true
        );
        case!(
            "rename key",
            Instruction::Rename(Rename::Key {
                table: "library",
                from: ("books", "authors"),
                to: ("library", "writers"),
                key,
                target: "authors"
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
                table: "library",
                from: (fk_index, "books"),
                to: (plain, "library")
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
                from: "genre",
                to: "category"
            }),
            data::enum_type::rename::write("genre", "category"),
            Order::RenameEnumTypes,
            Some(data::enum_type::rename::write("category", "genre")),
            false
        );
        case!(
            "rename enum value",
            Instruction::Rename(Rename::EnumValue {
                enum_name: "genre",
                from: "Roman",
                to: "Novel",
                places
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
                        table: "library",
                        named_for: "books",
                        index: &d.fk_index,
                        file,
                    }))
                }) as fn(&Data, File) -> String,
                "create",
            ),
            (
                |d, file| {
                    write(&Instruction::Delete(Delete::Index {
                        table: "library",
                        named_for: "books",
                        index: &d.fk_index,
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

    fn instructions<'a>(d: &'a Data, kinds: &[&str]) -> Vec<Instruction<'a>> {
        kinds
            .iter()
            .map(|kind| match *kind {
                "enum type" => Instruction::Create(Create::EnumType {
                    name: "genre",
                    values: &d.values,
                }),
                "enum value" => Instruction::Create(Create::EnumValue {
                    enum_name: "genre",
                    value: "Essai",
                }),
                "rename value" => Instruction::Rename(Rename::EnumValue {
                    enum_name: "genre",
                    from: "Roman",
                    to: "Novel",
                    places: &d.places,
                }),
                "create column" => Instruction::Create(Create::Column {
                    table: "books",
                    column: &d.summary,
                }),
                "delete column" => Instruction::Delete(Delete::Column {
                    table: "books",
                    column: &d.title,
                }),
                "rename column" => Instruction::Rename(Rename::Column {
                    table: "books",
                    from: "title",
                    to: "name",
                }),
                "rename table" => Instruction::Rename(Rename::Table {
                    from: "shelf",
                    to: "books",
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
