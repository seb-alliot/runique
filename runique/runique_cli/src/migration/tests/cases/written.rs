//! The migrations of a case, written by the steps `makemigrations` goes
//! through: the models read, the variants, the order of the files, their
//! content.
use super::*;
use crate::migration::{
    builder_data::read::{
        ReadState,
        collect_data::{EntitiesFolder, ModelFile},
        treat::{parse_enum_snapshot, parse_seaorm_source, treat_models},
    },
    orchestrator::tests::files_of,
    types::{EnumStorage, ParsedEnum},
    up::apply::prepare::{generate_enum_snapshot_file, generate_snapshot_file},
};

/// What the read gives on a project that declares `models`, its database
/// holding the tables of `migrated`.
pub(super) fn state(migrated: &[Model], models: &[Model]) -> ReadState {
    let read = |models: &[Model]| {
        let files = models
            .iter()
            .map(|(module, source)| ModelFile {
                module: module.to_string(),
                model: parse_model_from_source(source)
                    .unwrap_or_else(|e| panic!("{module}: {e}"))
                    .unwrap(),
            })
            .collect();
        treat_models(files, &[], &EntitiesFolder::default())
    };
    let (before, now) = (read(migrated), read(models));
    let enums: Vec<ParsedEnum> = enums_of_schemas(&before.schemas)
        .iter()
        .map(|found| parse_enum_snapshot(&generate_enum_snapshot_file(found)).unwrap())
        .collect();
    ReadState {
        snapshots: before
            .schemas
            .iter()
            .map(|schema| parse_seaorm_source(&generate_snapshot_file(schema)).unwrap())
            .collect(),
        enums,
        models: now.schemas,
        paused: now.paused,
        renames: now.renames,
        ..ReadState::default()
    }
}

/// The text of `generated/{name}.rs`: the migrations of the case for each
/// way an engine keeps an enum, whose files don't run in the same order, once
/// when they are the same.
pub(super) fn written(case: &Case) -> String {
    let of = |storage: EnumStorage| {
        [
            ("before", state(&[], case.before)),
            ("after", state(case.before, case.after)),
            ("expected", state(&[], case.after)),
        ]
        .map(|(step, state)| module(step, &filled(case, state, storage)))
        .concat()
    };
    let (database, text) = (of(EnumStorage::Database), of(EnumStorage::Text));
    if database == text {
        format!("pub mod database {{\n{database}}}\npub use database as text;\n")
    } else {
        format!("pub mod database {{\n{database}}}\npub mod text {{\n{text}}}\n")
    }
}

/// The migrations of `state`, given the values of the case.
pub(super) fn filled(
    case: &Case,
    mut state: ReadState,
    storage: EnumStorage,
) -> Vec<(String, String)> {
    for (table, column, value) in case.fill {
        state.fill(table, column, value);
    }
    files_of(&state, storage).unwrap_or_else(|e| panic!("{}: {e:?}", case.name))
}

/// The migrations of the change of `case`: the name of each and its content.
pub(super) fn files_of_the_change(case: &Case, storage: EnumStorage) -> Vec<(String, String)> {
    filled(case, state(case.before, case.after), storage)
}

fn module(step: &str, files: &[(String, String)]) -> String {
    let mut out = format!("pub mod {step} {{\n");
    for (name, content) in files {
        out.push_str(&format!("pub mod {name} {{\n{content}}}\n"));
    }
    let all: Vec<String> = files
        .iter()
        .map(|(name, _)| format!("Box::new({name}::Migration)"))
        .collect();
    out.push_str(&format!(
        "pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {{\nvec![{}]\n}}\n}}\n",
        all.join(", ")
    ));
    out
}

/// The text of `generated/mod.rs`: every case by its name.
pub(super) fn list(cases: &[Case]) -> String {
    let mut out = String::from(
        "//! Written by `write_the_migrations_of_every_case`.\nuse super::Migrations;\n\n",
    );
    for case in cases {
        out.push_str(&format!("#[rustfmt::skip]\nmod {};\n", case.name));
    }
    out.push_str("\n#[rustfmt::skip]\npub(super) fn migrations(case: &str, database: bool) -> Option<Migrations> {\n    Some(match (case, database) {\n");
    for case in cases {
        for (storage, database) in [("database", true), ("text", false)] {
            let of = |step: &str| format!("{step}: {}::{storage}::{step}::migrations()", case.name);
            out.push_str(&format!(
                "        ({:?}, {database}) => Migrations {{ {}, {}, {} }},\n",
                case.name,
                of("before"),
                of("after"),
                of("expected")
            ));
        }
    }
    out.push_str("        _ => return None,\n    })\n}\n");
    out
}
