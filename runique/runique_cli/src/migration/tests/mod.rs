//! Pure pipeline tests for `makemigrations`: no DB, no Docker.
//!
//! These cover the regressions found during the 2026-06-11 session:
//! - literal `[default: X]` values must be parsed and emitted,
//! - `bool` is a v2 type (nullable unless `required`),
//! - a CASCADE FK on a brand-new table is not a destructive change,
//! - the snapshot round-trip is stable (parse → snapshot → reparse → diff empty),
//! - enum value additions are detected.
//!
//! Laid out by what is tested: `parser`, `diff`, `generate`, `changes`, and
//! `pipeline` for what goes through all of them. What several of them share
//! is here.
mod cases;
mod changes;
mod diff;
mod generate;
mod parser;
mod pipeline;

use super::*;
pub(crate) use crate::migration::data::table::sample_table;

/// The manifest of the migration crate `runique new` writes, in `dir`.
pub(crate) fn write_manifest(dir: &std::path::Path) {
    std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"migration\"\n").unwrap();
}

/// The `src` of a migration crate holding `lib`, without the manifest: for
/// a plan written straight, without the master.
pub(crate) fn plan_src(dir: &crate::atomic::tests::TempDir, lib: Option<&str>) -> String {
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let path = src.to_str().unwrap().to_string();
    if let Some(content) = lib {
        std::fs::write(crate::migration::lib_path(&path), content).unwrap();
    }
    path
}

fn parse_model(src: &str) -> ParsedSchema {
    parse_model_from_source(src)
        .unwrap()
        .expect("model! source should parse")
        .schema
}

fn col<'a>(schema: &'a ParsedSchema, name: &str) -> &'a ParsedColumn {
    schema
        .columns
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("column `{name}` not found"))
}

/// The destructive elements of what the variants answered, each as the
/// line shown to the developer, in the order of the couples.
pub(crate) fn destructive_lines(diff: &Diff) -> Vec<String> {
    destructive_items(&diff.create, &diff.update, &diff.delete)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// What the variants answer for the given couples, each at any place: the
/// detection of the destructive elements doesn't read it.
fn answered(create: Vec<Create>, update: Vec<Update>, delete: Vec<Delete>) -> Diff {
    Diff {
        create: CreateAnswer(
            create
                .into_iter()
                .map(|couple| (Order::CreateColumns, couple))
                .collect(),
        ),
        update: UpdateAnswer(
            update
                .into_iter()
                .map(|couple| (Order::ModifyColumns, couple))
                .collect(),
        ),
        delete: DeleteAnswer(
            delete
                .into_iter()
                .map(|couple| (Order::DeleteColumns, couple))
                .collect(),
        ),
        ..Diff::default()
    }
}

fn cascade_fk() -> ParsedFk {
    ParsedFk {
        from_column: "parent_id".into(),
        to_table: "parent".into(),
        to_column: "id".into(),
        more_columns: Vec::new(),
        on_delete: crate::migration::FkAction::Cascade,
        on_update: crate::migration::FkAction::NoAction,
        name: None,
    }
}

const BLOG_SRC: &str = r#"
use runique::prelude::*;
model! {
    Blog,
    table: "blog",
    pk: id => Pk,
    {
        title:      text [required],
        view_count: int  [default: 0],
        is_active:  bool [default: true],
    }
}
"#;

/// What the four variants answer about one table, `previous` being its
/// snapshot and `current` its model: as the orchestrator keeps it.
pub(crate) fn compare(previous: &ParsedSchema, current: &ParsedSchema) -> Diff {
    compare_renamed(previous, current, &[])
}

/// The same when tables are renamed in the run (`renames`): `previous` is
/// then the snapshot under the name the table had. Table by table, it is
/// what the variants do for a whole run (`collect`): `rename` first, the
/// others receiving what it found in the table.
pub(crate) fn compare_renamed(
    previous: &ParsedSchema,
    current: &ParsedSchema,
    renames: &[RenameTable],
) -> Diff {
    let mut renamed: Vec<Rename> = renames
        .iter()
        .filter(|rename| rename.to == current.table_name)
        .cloned()
        .map(Rename::Table)
        .collect();
    let columns = RenameFound::collect_columns(previous, current);
    renamed.extend(RenameFound::collect_keys(previous, current, renames, &columns).0);
    renamed.extend(RenameFound::collect_indexes(previous, current, &columns).0);
    renamed.extend(columns.0);
    let renamed = RenameFound(renamed);
    let in_table = renamed.in_table(&current.table_name);
    let mut in_run = in_table.clone();
    in_run.0.extend(renames.iter().cloned().map(Rename::Table));
    // A key or an index that goes still has the name it was given under
    // the name the snapshot has.
    let named_for = previous.table_name.as_str();

    let mut created = CreateFound::collect_columns(previous, current, &in_table).0;
    created.extend(CreateFound::collect_keys(previous, current, &in_run).0);
    created.extend(CreateFound::collect_indexes(previous, current, &in_table).0);
    let updated = UpdateFound::collect_columns(previous, current, &in_table);
    let mut deleted = DeleteFound::collect_columns(previous, current, &in_table).0;
    deleted.extend(DeleteFound::collect_keys(previous, current, &in_run, named_for).0);
    deleted.extend(DeleteFound::collect_indexes(previous, current, &in_table).0);
    Diff {
        rename: RenameAnswer(renamed.treat().0),
        create: created_of(created),
        update: updated_of(updated.couples),
        delete: deleted_of(deleted),
        ..Diff::default()
    }
}

/// The answer of a variant that found `couples`.
pub(crate) fn renamed_of(couples: Vec<Rename>) -> RenameAnswer {
    RenameAnswer(RenameFound(couples).treat().0)
}

pub(crate) fn created_of(couples: Vec<Create>) -> CreateAnswer {
    CreateAnswer(CreateFound(couples).treat().0)
}

pub(crate) fn updated_of(couples: Vec<Update>) -> UpdateAnswer {
    UpdateAnswer(
        UpdateFound {
            couples,
            primary_keys: Vec::new(),
        }
        .treat()
        .couples,
    )
}

pub(crate) fn deleted_of(couples: Vec<Delete>) -> DeleteAnswer {
    DeleteAnswer(DeleteFound(couples).treat().0)
}

/// The file that changes the table `table`, from what the variants answered.
pub(crate) fn alter_file(table: &str, diff: &Diff) -> String {
    generate_alter_file(
        table,
        &diff.rename.of_table(table),
        &CreateAnswer(of_table(&diff.create.0, table)),
        &UpdateAnswer(of_table(&diff.update.0, table)),
        &DeleteAnswer(of_table(&diff.delete.0, table)),
    )
}

// ── The couples of the table "t", as the variants find them ──

fn added_column(column: ParsedColumn) -> Create {
    Create::Column(CreateColumn {
        table: "t".into(),
        column,
    })
}

fn added_key(key: ParsedFk) -> Create {
    Create::Key(CreateKey {
        table: "t".into(),
        key,
    })
}

fn added_index(index: ParsedIndex) -> Create {
    Create::Index(CreateIndex {
        table: "t".into(),
        index,
    })
}

fn dropped_column(column: ParsedColumn) -> Delete {
    Delete::Column(DeleteColumn {
        table: "t".into(),
        column,
    })
}

fn dropped_key(key: ParsedFk) -> Delete {
    Delete::Key(DeleteKey {
        table: "t".into(),
        target_at_run: key.to_table.clone(),
        key,
        named_for: "t".into(),
    })
}

fn dropped_index(index: ParsedIndex) -> Delete {
    Delete::Index(DeleteIndex {
        table: "t".into(),
        index,
    })
}

fn renamed_column(from: &str, to: &str) -> Rename {
    Rename::Column(RenameColumn {
        table: "t".into(),
        from: from.into(),
        to: to.into(),
    })
}

fn updated_column(from: ParsedColumn, to: ParsedColumn) -> Update {
    Update::Column(UpdateColumn {
        table: "t".into(),
        name: to.name.clone(),
        from,
        to,
    })
}

fn up_down(sql: &str) -> (&str, &str) {
    let mut parts = sql.split("async fn down");
    let up = parts.next().unwrap_or("");
    let down = parts.next().unwrap_or("");
    (up, down)
}

fn fk(from: &str, to_table: &str) -> ParsedFk {
    ParsedFk {
        from_column: from.into(),
        to_table: to_table.into(),
        to_column: "id".into(),
        more_columns: Vec::new(),
        on_delete: crate::migration::FkAction::NoAction,
        on_update: crate::migration::FkAction::NoAction,
        name: None,
    }
}

const TYPES_MODEL: &str = r#"
use runique::prelude::*;
model! {
    Mix,
    table: "mix",
    pk: id => Pk,
    {
        price:   decimal [nullable, max_digits: 10, decimal_places: 2],
        active:  bool [nullable],
        ref_id:  uuid [nullable],
        payload: json [nullable],
        big:     bigint [nullable],
        ratio:   float [nullable],
    }
}
"#;

/// `person` with `field` and an `age` column nothing touches.
fn person(field: &str) -> ParsedSchema {
    parse_model(&format!(
        r#"model! {{ Person, table: "person", pk: id => i32, {{ {field}, age: int [nullable] }} }}"#
    ))
}
