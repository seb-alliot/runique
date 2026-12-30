//! The snapshots of each case, taken back by its migrations: what they were
//! before it, on each way an engine keeps an enum.
use std::fs;

use super::{
    CASES, Case,
    written::{files_of_the_change, filled, state},
};
use crate::{
    atomic::tests::TempDir,
    migration::{
        builder_rollback::{
            changed_from::put_back,
            changes::read_changes,
            snapshots::{NamesBefore, Snapshots, undone_changes},
        },
        data::enum_type::file_name,
        enums_of_schemas,
        types::{EnumStorage, ParsedColumn, ParsedEnum, ParsedSchema},
        up::apply::cleared_files,
        utils::{Direction, enum_name_of},
    },
};

/// The models of the case once `migration up` applied their renames, then
/// once `migration down` took them back.
fn models_given_back(case: &Case, storage: EnumStorage) -> (Vec<super::Model>, NamesBefore) {
    let dir = TempDir::new();
    let entities = dir.path().to_str().unwrap();
    let path = |module: &str| dir.path().join(format!("{module}.rs"));
    for (module, source) in case.after {
        fs::write(path(module), source).unwrap();
    }
    let (tables, enums) = migrated(case.after);
    let tables: Vec<(bool, String)> = tables
        .into_iter()
        .map(|table| (false, table.table_name))
        .collect();
    let enums: Vec<String> = enums.iter().map(|found| file_name(&found.name)).collect();
    for (path, content) in cleared_files(entities, &tables, &enums).unwrap() {
        fs::write(path, content).unwrap();
    }
    for (module, _) in case.after {
        let cleared = fs::read_to_string(path(module)).unwrap();
        assert!(
            !cleared.contains("changed_from"),
            "{}: {cleared}",
            case.name
        );
    }
    let given = put_back(entities, &rolled_back(case, storage).names_before()).unwrap();
    for (path, content) in given.files {
        fs::write(path, content).unwrap();
    }
    let models = case
        .after
        .iter()
        .map(|(module, _)| {
            let source = fs::read_to_string(path(module)).unwrap();
            (*module, &*source.leak())
        })
        .collect();
    (models, given.left_out)
}

/// The snapshots once `models` are migrated.
fn migrated(models: &[super::Model]) -> (Vec<ParsedSchema>, Vec<ParsedEnum>) {
    let tables = state(models, models).snapshots;
    let enums = enums_of_schemas(&tables);
    (tables, enums)
}

/// `snapshots` without what no command looks at: the order of the things,
/// and the case an enum is written in.
fn compared(
    (tables, enums): (Vec<ParsedSchema>, Vec<ParsedEnum>),
) -> (Vec<ParsedSchema>, Vec<(String, Vec<String>)>) {
    let mut tables: Vec<ParsedSchema> = tables
        .into_iter()
        .map(|mut table| {
            table.columns = table
                .columns
                .iter()
                .map(|column| {
                    let mut values = column.enum_string_values.clone();
                    values.sort();
                    ParsedColumn {
                        enum_name: (!values.is_empty()).then(|| enum_name_of(column)),
                        enum_string_values: values,
                        ..column.clone()
                    }
                })
                .collect();
            table.columns.sort_by(|a, b| a.name.cmp(&b.name));
            table.indexes.sort_by(|a, b| a.name.cmp(&b.name));
            table
                .foreign_keys
                .sort_by(|a, b| a.from_column.cmp(&b.from_column));
            table.extensions.sort();
            table
        })
        .collect();
    tables.sort_by(|a, b| a.table_name.cmp(&b.table_name));
    let mut enums: Vec<(String, Vec<String>)> = enums
        .into_iter()
        .map(|mut found| {
            found.values.sort();
            (found.name, found.values)
        })
        .collect();
    enums.sort();
    (tables, enums)
}

fn rolled_back(case: &Case, storage: EnumStorage) -> Snapshots {
    let (tables, enums) = migrated(case.after);
    let mut snapshots = Snapshots::of(tables, enums);
    for (name, content) in files_of_the_change(case, storage).iter().rev() {
        let [up, down] = [Direction::Up, Direction::Down].map(|direction| {
            let read = read_changes(content, direction).unwrap();
            assert!(
                read.not_understood.is_empty(),
                "{}: {name}: {:?}",
                case.name,
                read.not_understood
            );
            read.changes
        });
        snapshots.roll_back(undone_changes(up, down), None);
    }
    snapshots
}

#[test]
fn the_snapshots_of_every_case_are_what_they_were() {
    let mut different = Vec::new();
    for case in CASES {
        for storage in [EnumStorage::Database, EnumStorage::Text] {
            let found = compared(rolled_back(case, storage).schemas());
            let wanted = compared(migrated(case.before));
            if found != wanted {
                different.push(format!(
                    "{} {storage:?}\n  found  {found:?}\n  wanted {wanted:?}",
                    case.name
                ));
            }
        }
    }
    assert!(different.is_empty(), "{}", different.join("\n"));
}

// The next `makemigrations` writes the change again, the renames included.
#[test]
fn the_models_of_every_case_ask_for_the_same_change_again() {
    let mut different = Vec::new();
    for case in CASES {
        for storage in [EnumStorage::Database, EnumStorage::Text] {
            let (models, left_out) = models_given_back(case, storage);
            let found = filled(case, state(case.before, &models), storage);
            if found != files_of_the_change(case, storage) || !left_out.is_empty() {
                different.push(format!(
                    "{} {storage:?}\n  left out {left_out:?}\n  {models:#?}",
                    case.name
                ));
            }
        }
    }
    assert!(different.is_empty(), "{}", different.join("\n"));
}
