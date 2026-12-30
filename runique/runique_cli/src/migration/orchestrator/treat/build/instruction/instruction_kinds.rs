//! What a migration file may be asked to do, action by action.
use super::write;
use crate::migration::{
    data::{
        Order,
        enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
        enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
        table::rename::RenameTable,
    },
    types::{ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema},
    utils::{
        Direction,
        treat::{down, up},
    },
};

/// Which file an instruction is written for: a migration, which runs, or a
/// snapshot, which `parse_seaorm_source` reads back and so keeps to plain
/// statements (keys apart from their table, an index dropped by SeaORM).
#[derive(Clone, Copy)]
pub(crate) enum File {
    Migration,
    Snapshot,
}

pub(crate) enum Instruction {
    Create(Create),
    Delete(Delete),
    Modify(Modify),
    Rename(Rename),
}

pub(crate) enum Create {
    /// `renamed`: the tables that have another name at that moment than the
    /// one `schema` points to.
    Table {
        schema: ParsedSchema,
        forward: Vec<ParsedFk>,
        renamed: Vec<RenameTable>,
        file: File,
    },
    Column {
        table: String,
        column: ParsedColumn,
    },
    /// `target`: the name the table it points to has at that moment.
    Key {
        table: String,
        name: String,
        key: ParsedFk,
        target: String,
        file: File,
    },
    /// Each key with the table it starts from.
    CycleKeys {
        keys: Vec<(String, ParsedFk)>,
    },
    Index {
        table: String,
        index: ParsedIndex,
        file: File,
    },
    EnumType(CreateEnumType),
    EnumValue(CreateEnumValue),
    Extension {
        name: String,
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
    /// `target`: the name the table it points to has at that moment.
    Key {
        table: String,
        name: String,
        key: ParsedFk,
        target: String,
        file: File,
    },
    /// Each key with the table it starts from.
    CycleKeys {
        keys: Vec<(String, ParsedFk)>,
    },
    Index {
        table: String,
        index: ParsedIndex,
        file: File,
    },
    EnumType(DeleteEnumType),
    EnumValue(DeleteEnumValue),
    /// The value the `up` of the same migration added.
    AddedEnumValue(CreateEnumValue),
}

pub(crate) enum Modify {
    Column {
        table: String,
        from: ParsedColumn,
        to: ParsedColumn,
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
    /// `from` and `to`: the name of the key, before and after. `target`: the
    /// name the table it points to has at that moment.
    Key {
        table: String,
        from: String,
        to: String,
        key: ParsedFk,
        target: String,
    },
    Index {
        table: String,
        from: ParsedIndex,
        to: ParsedIndex,
    },
    EnumType(RenameEnumType),
    EnumValue(RenameEnumValue),
}

/// An action given alone is the instruction holding it.
macro_rules! instruction_from {
    ($($action:ident),+) => {$(
        impl From<$action> for Instruction {
            fn from(action: $action) -> Self {
                Instruction::$action(action)
            }
        }
    )+};
}
instruction_from!(Create, Delete, Modify, Rename);

impl Instruction {
    /// When this instruction runs in `up`: its action and its object say it.
    pub(crate) fn order(&self) -> Order {
        match self {
            Instruction::Create(what) => match what {
                Create::EnumType(CreateEnumType { .. }) => Order::CreateEnumTypes,
                Create::Table { .. } => Order::CreateTable,
                Create::Column { .. } => Order::CreateColumns,
                Create::Key { .. } => Order::CreateKeys,
                Create::Index { .. } => Order::CreateIndexes,
                Create::CycleKeys { .. } => Order::CreateCycleKeys,
                Create::Extension { .. } => Order::CreateExtensions,
                Create::EnumValue(CreateEnumValue { .. }) => Order::CreateEnumValues,
            },
            Instruction::Delete(what) => match what {
                Delete::Index { .. } => Order::DeleteIndexes,
                Delete::Key { .. } | Delete::CycleKeys { .. } => Order::DeleteKeys,
                Delete::EnumValue(DeleteEnumValue { .. })
                | Delete::AddedEnumValue(CreateEnumValue { .. }) => Order::DeleteEnumValues,
                Delete::Column { .. } => Order::DeleteColumns,
                Delete::Table { .. } => Order::DeleteTable,
                Delete::EnumType(DeleteEnumType { .. }) => Order::DeleteEnumTypes,
            },
            Instruction::Modify(what) => match what {
                Modify::Column { .. } | Modify::EnumColumn { .. } => Order::ModifyColumns,
            },
            Instruction::Rename(what) => match what {
                Rename::Table { .. } => Order::RenameTable,
                Rename::Index { .. } => Order::RenameIndexes,
                Rename::Key { .. } => Order::RenameKeys,
                Rename::Column { .. } => Order::RenameColumns,
                Rename::EnumType(RenameEnumType { .. }) => Order::RenameEnumTypes,
                Rename::EnumValue(RenameEnumValue { .. }) => Order::RenameEnumValues,
            },
        }
    }
}

/// A body of a migration, from the instructions of its `up` in any order:
/// the branch its direction names (`utils::treat::up`, `utils::treat::down`), written.
pub(in crate::migration::orchestrator::treat::build) fn body(
    instructions: &[Instruction],
    direction: Direction,
) -> String {
    match direction {
        Direction::Up => up(instructions).into_iter().map(write).collect(),
        Direction::Down => down(instructions).iter().map(write).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::chain;
    use super::*;
    use crate::migration::data::{self};
    use crate::migration::types::{ColumnType, EnumPlace, FkAction};

    fn column(name: &str, col_type: ColumnType) -> ParsedColumn {
        ParsedColumn {
            name: name.into(),
            col_type,
            nullable: true,
            ..ParsedColumn::default()
        }
    }

    fn essai(places: &[EnumPlace]) -> CreateEnumValue {
        CreateEnumValue {
            enum_name: "genre".into(),
            value: "Essai".into(),
            former_values: vec!["Roman".into()],
            places: places.to_vec(),
        }
    }

    /// Everything an instruction of each kind is made of.
    struct Data {
        title: ParsedColumn,
        summary: ParsedColumn,
        /// `title`, once it has entered an enum.
        genre: ParsedColumn,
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
                genre: ParsedColumn {
                    enum_name: Some("Genre".into()),
                    enum_string_values: vec!["Roman".into()],
                    ..title.clone()
                },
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
                    more_columns: Vec::new(),
                    on_delete: FkAction::Cascade,
                    on_update: FkAction::NoAction,
                    name: None,
                },
                fk_index: ParsedIndex {
                    name: "idx_books_author_id".into(),
                    columns: vec!["author_id".into()],
                    unique: false,
                    ..ParsedIndex::default()
                },
                plain_index: ParsedIndex {
                    name: "idx_library_title".into(),
                    columns: vec!["title".into()],
                    unique: true,
                    ..ParsedIndex::default()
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

    /// One instruction with everything the three questions asked of it must
    /// answer: its text, its place in `up` and its inverse (`None` when
    /// nothing undoes it).
    struct Case {
        name: &'static str,
        instruction: Instruction,
        written: String,
        order: Order,
        inverse: Option<String>,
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
            ($name:expr, $instruction:expr, $written:expr, $order:expr, $inverse:expr) => {
                out.push(Case {
                    name: $name,
                    instruction: $instruction,
                    written: $written,
                    order: $order,
                    inverse: $inverse,
                })
            };
        }

        case!(
            "create table",
            Instruction::Create(Create::Table {
                schema: d.schema.clone(),
                forward: forward.iter().map(|key| (*key).clone()).collect(),
                renamed: Vec::new(),
                file: File::Migration
            }),
            data::table::create::write(&d.schema, forward, &[], File::Migration),
            Order::CreateTable,
            Some(data::table::delete::write("books", false))
        );
        case!(
            "create column",
            Instruction::Create(Create::Column {
                table: "books".into(),
                column: title.clone()
            }),
            data::column::create::write("books", title),
            Order::CreateColumns,
            Some(data::column::delete::write("books", "title"))
        );
        case!(
            "create key",
            Instruction::Create(Create::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                target: "authors".into(),
                file: File::Migration
            }),
            data::key::create::write("books", &key_name(), key, "authors"),
            Order::CreateKeys,
            Some(data::key::delete::write(
                "books",
                &key_name(),
                key,
                "authors"
            ))
        );
        case!(
            "create key in a snapshot",
            Instruction::Create(Create::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                target: "authors".into(),
                file: File::Snapshot
            }),
            data::key::create::snapshot_key("books", &key_name(), key),
            Order::CreateKeys,
            Some(data::key::delete::snapshot_key("books", &key_name()))
        );
        case!(
            "create cycle keys",
            Instruction::Create(Create::CycleKeys {
                keys: owned_cycle()
            }),
            data::key::create::cycle_keys(cycle),
            Order::CreateCycleKeys,
            Some(data::key::delete::cycle_keys(cycle))
        );
        case!(
            "create index",
            Instruction::Create(Create::Index {
                table: "library".into(),
                index: fk_index.clone(),
                file: File::Migration
            }),
            data::index::create::write("library", fk_index),
            Order::CreateIndexes,
            Some(data::index::delete::write("library", fk_index))
        );
        case!(
            "create index in a snapshot",
            Instruction::Create(Create::Index {
                table: "library".into(),
                index: fk_index.clone(),
                file: File::Snapshot
            }),
            data::index::create::write("library", fk_index),
            Order::CreateIndexes,
            Some(data::index::delete::snapshot_index("library", fk_index))
        );
        case!(
            "create enum type",
            Instruction::Create(Create::EnumType(CreateEnumType {
                name: "genre".into(),
                values: values.to_vec()
            })),
            data::enum_type::create::write("genre", values),
            Order::CreateEnumTypes,
            Some(data::enum_type::delete::write("genre"))
        );
        case!(
            "create enum value",
            Instruction::Create(Create::EnumValue(essai(places))),
            data::enum_value::create::write("genre", "Essai"),
            Order::CreateEnumValues,
            Some(data::enum_value::remove::write(&essai(places)))
        );
        case!(
            "delete added enum value",
            Instruction::Delete(Delete::AddedEnumValue(essai(places))),
            data::enum_value::remove::write(&essai(places)),
            Order::DeleteEnumValues,
            Some(data::enum_value::create::write("genre", "Essai"))
        );
        case!(
            "delete table if exists",
            Instruction::Delete(Delete::Table {
                name: "books".into(),
                if_exists: true
            }),
            data::table::delete::write("books", true),
            Order::DeleteTable,
            None
        );
        case!(
            "delete table",
            Instruction::Delete(Delete::Table {
                name: "books".into(),
                if_exists: false
            }),
            data::table::delete::write("books", false),
            Order::DeleteTable,
            None
        );
        case!(
            "delete column",
            Instruction::Delete(Delete::Column {
                table: "books".into(),
                column: title.clone()
            }),
            data::column::delete::write("books", "title"),
            Order::DeleteColumns,
            Some(data::column::create::write("books", title))
        );
        case!(
            "delete key",
            Instruction::Delete(Delete::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                target: "authors".into(),
                file: File::Migration
            }),
            data::key::delete::write("books", &key_name(), key, "authors"),
            Order::DeleteKeys,
            Some(data::key::create::write(
                "books",
                &key_name(),
                key,
                "authors"
            ))
        );
        case!(
            "delete key in a snapshot",
            Instruction::Delete(Delete::Key {
                table: "books".into(),
                name: key_name(),
                key: key.clone(),
                target: "authors".into(),
                file: File::Snapshot
            }),
            data::key::delete::snapshot_key("books", &key_name()),
            Order::DeleteKeys,
            Some(data::key::create::snapshot_key("books", &key_name(), key))
        );
        case!(
            "delete cycle keys",
            Instruction::Delete(Delete::CycleKeys {
                keys: owned_cycle()
            }),
            data::key::delete::cycle_keys(cycle),
            Order::DeleteKeys,
            Some(data::key::create::cycle_keys(cycle))
        );
        case!(
            "delete index",
            Instruction::Delete(Delete::Index {
                table: "library".into(),
                index: fk_index.clone(),
                file: File::Migration
            }),
            data::index::delete::write("library", fk_index),
            Order::DeleteIndexes,
            Some(data::index::create::write("library", fk_index))
        );
        case!(
            "delete index in a snapshot",
            Instruction::Delete(Delete::Index {
                table: "library".into(),
                index: fk_index.clone(),
                file: File::Snapshot
            }),
            data::index::delete::snapshot_index("library", fk_index),
            Order::DeleteIndexes,
            Some(data::index::create::write("library", fk_index))
        );
        case!(
            "delete enum type",
            Instruction::Delete(Delete::EnumType(DeleteEnumType {
                name: "genre".into(),
                values: values.to_vec()
            })),
            data::enum_type::delete::write("genre"),
            Order::DeleteEnumTypes,
            Some(data::enum_type::create::write("genre", values))
        );
        case!(
            "delete enum value",
            Instruction::Delete(Delete::EnumValue(DeleteEnumValue {
                enum_name: "genre".into(),
                value: "Essai".into(),
                change_to: Some("Roman".into()),
                places: places.to_vec(),
            })),
            data::enum_value::delete::write(&DeleteEnumValue {
                enum_name: "genre".into(),
                value: "Essai".into(),
                change_to: Some("Roman".into()),
                places: places.to_vec(),
            }),
            Order::DeleteEnumValues,
            Some(data::enum_value::create::write("genre", "Essai"))
        );
        case!(
            "modify column",
            Instruction::Modify(Modify::Column {
                table: "books".into(),
                from: title.clone(),
                to: summary.clone()
            }),
            data::column::update::write("books", title, summary),
            Order::ModifyColumns,
            Some(data::column::update::write("books", summary, title))
        );
        case!(
            "modify enum column",
            Instruction::Modify(Modify::EnumColumn {
                table: "books".into(),
                from: title.clone(),
                to: d.genre.clone()
            }),
            data::enum_column::update::write("books", title, &d.genre),
            Order::ModifyColumns,
            Some(data::enum_column::update::write("books", &d.genre, title))
        );
        case!(
            "rename table",
            Instruction::Rename(Rename::Table {
                from: "books".into(),
                to: "library".into()
            }),
            data::table::rename::write("books", "library"),
            Order::RenameTable,
            Some(data::table::rename::write("library", "books"))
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
            Some(data::column::rename::write("books", "name", "title"))
        );
        case!(
            "rename key",
            Instruction::Rename(Rename::Key {
                table: "library".into(),
                from: key_name(),
                to: "library_author_id_writers_fkey".into(),
                key: key.clone(),
                target: "authors".into()
            }),
            data::key::rename::write(
                "library",
                "books_author_id_authors_fkey",
                "library_author_id_writers_fkey",
                key,
                "authors"
            ),
            Order::RenameKeys,
            Some(data::key::rename::write(
                "library",
                "library_author_id_writers_fkey",
                "books_author_id_authors_fkey",
                key,
                "authors"
            ))
        );
        case!(
            "rename index",
            Instruction::Rename(Rename::Index {
                table: "library".into(),
                from: fk_index.clone(),
                to: plain.clone()
            }),
            data::index::rename::write("library", fk_index, plain),
            Order::RenameIndexes,
            Some(data::index::rename::write("library", plain, fk_index))
        );
        case!(
            "rename enum type",
            Instruction::Rename(Rename::EnumType(RenameEnumType {
                from: "genre".into(),
                to: "category".into()
            })),
            data::enum_type::rename::write("genre", "category"),
            Order::RenameEnumTypes,
            Some(data::enum_type::rename::write("category", "genre"))
        );
        case!(
            "rename enum value",
            Instruction::Rename(Rename::EnumValue(RenameEnumValue {
                enum_name: "genre".into(),
                from: "Roman".into(),
                to: "Novel".into(),
                places: places.to_vec()
            })),
            data::enum_value::rename::write("genre", "Roman", "Novel", places),
            Order::RenameEnumValues,
            Some(data::enum_value::rename::write(
                "genre", "Novel", "Roman", places
            ))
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
                    // Created the same way in both files; only its drop
                    // differs, which `inverse` covers.
                    if (a.name, b.name) == ("create index", "create index in a snapshot") {
                        continue;
                    }
                    assert_ne!(a.written, b.written, "{} / {}", a.name, b.name);
                }
            }
        });
    }

    // An index is dropped through the runtime in a migration, by a plain
    // statement in a snapshot.
    #[test]
    fn an_index_is_dropped_differently_in_a_migration_and_in_a_snapshot() {
        let d = Data::new();
        let dropped = |file| {
            write(&Instruction::Delete(Delete::Index {
                table: "library".into(),
                index: d.fk_index.clone(),
                file,
            }))
        };
        assert!(dropped(File::Migration).contains("runtime::drop_index("));
        assert!(!dropped(File::Snapshot).contains("runtime"));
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
            CreateEnumValues,
            RenameTable,
            CreateTable,
            RenameIndexes,
            RenameKeys,
            DeleteKeys,
            DeleteIndexes,
            RenameColumns,
            ModifyColumns,
            CreateColumns,
            CreateIndexes,
            CreateKeys,
            CreateCycleKeys,
            RenameEnumValues,
            DeleteEnumValues,
            DeleteColumns,
            DeleteTable,
            DeleteEnumTypes,
        ];
        assert!(places.windows(2).all(|pair| pair[0] < pair[1]));
    }

    // Every arm of `inverse`, by the text of what it gives, and `None` for
    // the two cases nothing undoes.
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
            assert_eq!(without, ["delete table if exists", "delete table"]);
        });
    }

    // Undone twice, a case that can be undone is itself again. A merged value
    // is not: it comes back, then leaves as an added one.
    #[test]
    fn the_inverse_of_an_inverse_is_the_instruction() {
        with_cases!(|cases| {
            for case in &cases {
                let Some(inverse) = case.instruction.inverse() else {
                    continue;
                };
                // A dropped table is not undone.
                let Some(again) = inverse.inverse() else {
                    assert_eq!(case.name, "create table");
                    continue;
                };
                if case.name == "delete enum value" {
                    continue;
                }
                assert_eq!(write(&again), case.written, "{}", case.name);
            }
        });
    }

    fn instructions(d: &Data, kinds: &[&str]) -> Vec<Instruction> {
        kinds
            .iter()
            .map(|kind| match *kind {
                "enum type" => Instruction::Create(Create::EnumType(CreateEnumType {
                    name: "genre".into(),
                    values: d.values.clone(),
                })),
                "enum value" => Instruction::Create(Create::EnumValue(essai(&d.places))),
                "rename value" => Instruction::Rename(Rename::EnumValue(RenameEnumValue {
                    enum_name: "genre".into(),
                    from: "Roman".into(),
                    to: "Novel".into(),
                    places: d.places.clone(),
                })),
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

    // `Up` puts the instructions in their order, whatever the order given.
    #[test]
    fn up_is_the_instructions_in_their_order() {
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
        assert_eq!(body(&given, Direction::Up), expected);

        let given = instructions(&d, &["rename value", "create column", "enum type"]);
        let all = [
            data::enum_type::create::write("genre", &d.values),
            data::column::create::write("books", &d.summary),
            data::enum_value::rename::write("genre", "Roman", "Novel", &d.places),
        ]
        .concat();
        assert_eq!(body(&given, Direction::Up), all);
    }

    // `Down` runs that order backwards, each instruction replaced by its
    // inverse, and leaves out what nothing undoes.
    #[test]
    fn down_is_up_backwards_with_inverses() {
        let d = Data::new();
        let given = instructions(&d, &["delete column", "rename table"]);
        assert_eq!(
            body(&given, Direction::Down),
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
        assert_eq!(body(&given, Direction::Down), all);

        // An added value comes before the column, which may take it as its
        // default, and leaves after it. It has rows to write on every engine.
        let given = instructions(&d, &["enum value", "create column"]);
        let undone = [
            data::column::delete::write("books", "summary"),
            data::enum_value::remove::write(&essai(&d.places)),
        ]
        .concat();
        assert_eq!(body(&given, Direction::Down), undone);
        assert_eq!(
            body(&given, Direction::Up),
            [
                data::enum_value::create::write("genre", "Essai"),
                data::column::create::write("books", &d.summary),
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
