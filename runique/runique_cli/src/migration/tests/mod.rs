//! Pure pipeline tests for `makemigrations` — no DB, no Docker.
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
mod changes;
mod diff;
mod generate;
mod parser;
mod pipeline;

use super::*;
use crate::migration::collect_destructive_messages;
use crate::migration::orchestrator::table_changes;

fn parse_model(src: &str) -> ParsedSchema {
    parse_schema_from_source(src)
        .unwrap()
        .expect("model! source should parse")
        .1
}

fn col<'a>(schema: &'a ParsedSchema, name: &str) -> &'a ParsedColumn {
    schema
        .columns
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("column `{name}` not found"))
}

/// Minimal `Changes` for destructive-guard tests.
fn change(
    is_new_table: bool,
    added_fks: Vec<ParsedFk>,
    dropped_columns: Vec<ParsedColumn>,
) -> Changes {
    Changes {
        table_name: "t".into(),
        dropped_columns,
        added_fks,
        table: if is_new_table {
            crate::migration::TableChange::Created
        } else {
            crate::migration::TableChange::Altered
        },
        ..Default::default()
    }
}

fn cascade_fk() -> ParsedFk {
    ParsedFk {
        from_column: "parent_id".into(),
        to_table: "parent".into(),
        to_column: "id".into(),
        on_delete: crate::migration::FkAction::Cascade,
        on_update: crate::migration::FkAction::NoAction,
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

fn empty_changes() -> Changes {
    Changes {
        table_name: "t".into(),
        ..Default::default()
    }
}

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
    renamed.extend(RenameFound::collect_keys(previous, current, renames).0);
    renamed.extend(RenameFound::collect_indexes(previous, current).0);
    renamed.extend(RenameFound::collect_columns(previous, current).0);
    let renamed = RenameFound(renamed);
    let in_table = renamed.in_table(&current.table_name);
    // A key or an index that goes still has the name it was given under
    // the name the snapshot has.
    let named_for = previous.table_name.as_str();

    let mut created = CreateFound::collect_columns(previous, current, &in_table).0;
    created.extend(CreateFound::collect_keys(previous, current, &in_table).0);
    created.extend(CreateFound::collect_indexes(previous, current, &in_table).0);
    let updated = UpdateFound::collect_columns(previous, current, &in_table);
    let mut deleted = DeleteFound::collect_columns(previous, current, &in_table).0;
    deleted.extend(DeleteFound::collect_keys(previous, current, &in_table, named_for).0);
    deleted.extend(DeleteFound::collect_indexes(previous, current, &in_table, named_for).0);
    Diff {
        rename: RenameAnswer(renamed.treat().0),
        create: created_of(created),
        update: updated_of(updated.0),
        delete: deleted_of(deleted),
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
    UpdateAnswer(UpdateFound(couples).treat().0)
}

pub(crate) fn deleted_of(couples: Vec<Delete>) -> DeleteAnswer {
    DeleteAnswer(DeleteFound(couples).treat().0)
}

/// The file that changes the table `table`, from what the variants answered.
pub(crate) fn alter_file(table: &str, diff: &Diff) -> String {
    generate_alter_file(
        table,
        &diff.rename,
        &diff.create,
        &diff.update,
        &diff.delete,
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
        key,
        named_for: "t".into(),
    })
}

fn dropped_index(index: ParsedIndex) -> Delete {
    Delete::Index(DeleteIndex {
        table: "t".into(),
        index,
        named_for: "t".into(),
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
        on_delete: crate::migration::FkAction::NoAction,
        on_update: crate::migration::FkAction::NoAction,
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
