use std::path::{Path, PathBuf};

use anyhow::Result;

use super::{extend_snapshot_content, generate_snapshot_file};
use crate::migration::{
    ParsedEnum, ParsedSchema, builder_data::read::collect_data::snapshots as snapshot,
    extend_snapshot_file_path, snapshot_file_path, table_snapshot_on_disk, utils::rename_value_of,
};

/// The snapshots of the tables `applied` enums are used by, when no migration
/// of their own rewrites them (`rewritten`) or takes them away (`gone`): as
/// (path, content), each with its enum columns as the enum is now: its name,
/// its values, and the defaults and conditions of indexes that hold a renamed
/// one. A renamed enum has no migration of its tables: without this, their
/// snapshots would still have it as it was, and the rename would be found
/// again.
///
/// Only what follows the enum changes: the rest of a snapshot is written back as it
/// was read, never from the model, which may hold changes not migrated yet.
pub(crate) fn tables_following_their_enums(
    migrations_path: &str,
    applied: &[ParsedEnum],
    declared: &[ParsedSchema],
    rewritten: &[String],
    gone: &[String],
) -> Result<Vec<(PathBuf, String)>> {
    // (path, the snapshot as read then corrected, of an extension)
    let mut followed: Vec<(String, ParsedSchema, bool)> = Vec::new();
    for found in applied {
        for place in &found.places {
            if rewritten.contains(&place.table) || gone.contains(&place.table) {
                continue;
            }
            let of_model = table_snapshot_on_disk(migrations_path, &place.table);
            let of_extension = extend_snapshot_file_path(migrations_path, &place.table);
            let (path, extension) = if Path::new(&of_model).exists() {
                (of_model, false)
            } else if Path::new(&of_extension).exists() {
                (of_extension, true)
            } else {
                continue;
            };
            // A snapshot that doesn't record lengths can't be written back
            // as it was read: `makemigrations` rewrites it first.
            if !snapshot::records_lengths(&path)? {
                continue;
            }
            let index = match followed.iter().position(|(known, ..)| *known == path) {
                Some(index) => index,
                None => {
                    followed.push((path.clone(), snapshot::parse_create_file(&path)?, extension));
                    followed.len() - 1
                }
            };
            // The name as the model writes it, which the snapshot keeps.
            let declared_name = declared
                .iter()
                .find(|schema| schema.table_name == place.table)
                .and_then(|schema| schema.columns.iter().find(|c| c.name == place.column))
                .and_then(|column| column.enum_name.clone());
            let schema = &mut followed[index].1;
            for change in &found.changes {
                rename_value_of(schema, &place.column, &change.from, &change.to);
            }
            if let Some(column) = schema
                .columns
                .iter_mut()
                .find(|column| column.name == place.column)
            {
                column.enum_name = declared_name;
                column.enum_string_values = found.values.clone();
            }
        }
    }
    Ok(followed
        .into_iter()
        .map(|(path, schema, extension)| {
            // Read where it is, written in `snapshots/tables/`: one still in
            // the former folder moves with the batch.
            if extension {
                (PathBuf::from(path), extend_snapshot_content(&schema))
            } else {
                (
                    PathBuf::from(snapshot_file_path(migrations_path, &schema.table_name)),
                    generate_snapshot_file(&schema),
                )
            }
        })
        .collect())
}
