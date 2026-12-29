use anyhow::Result;
use runique_i18n::keys::cli::makemigrations::error;

use crate::{
    migration::{
        orchestrator::Diff,
        types::{ParsedFk, ParsedSchema},
    },
    utils::Refusal,
};

/// Refuses what would make the migration of a key of several columns stop
/// halfway. The database takes such a key only while the columns it refers
/// to are unique together, and the files of the tables that change run by the
/// name of the table, not by their keys. So the group must be there before
/// the run (`snapshots`) when its table is, and it can't go nor change its
/// names in a run where the key still holds it or goes too. A table created
/// with its group comes before the keys to it, and one table is changed in a
/// single file, which does it in order.
pub(super) fn key_targets(snapshots: &[ParsedSchema], diff: &Diff) -> Result<()> {
    let renamed = diff.rename.tables();
    let former = |table: &str| -> String {
        renamed
            .iter()
            .find(|rename| rename.to == table)
            .map_or(table, |rename| &rename.from)
            .to_string()
    };
    let now = |table: &str| -> String {
        renamed
            .iter()
            .find(|rename| rename.from == table)
            .map_or(table, |rename| &rename.to)
            .to_string()
    };

    let created = diff.create.tables().into_iter().flat_map(|created| {
        let table = created.table.table_name;
        let keys = created.table.foreign_keys.into_iter();
        keys.map(move |key| (table.clone(), key))
    });
    let added = diff
        .create
        .keys()
        .into_iter()
        .map(|new| (new.table, new.key));
    for (table, key) in created.chain(added) {
        if !key.has_several_columns() || key.to_table == table {
            continue;
        }
        let before = former(&key.to_table);
        let not_yet = snapshots
            .iter()
            .find(|snapshot| snapshot.table_name == before)
            .is_some_and(|target| !keeps_unique(target, &key));
        if not_yet {
            let target = key.to_table.as_str();
            return Err(Refusal::new(
                error::KEY_COLUMNS_NOT_UNIQUE_YET,
                [table.as_str(), shown(&key).as_str(), target, target],
            )
            .about_table(&table)
            .into());
        }
    }

    let (dropped, removed) = (diff.delete.tables(), diff.delete.keys());
    let (indexes, columns) = (diff.delete.indexes(), diff.rename.columns());
    for snapshot in snapshots {
        let table = now(&snapshot.table_name);
        for key in &snapshot.foreign_keys {
            if !key.has_several_columns() {
                continue;
            }
            let target = now(&key.to_table);
            let goes = dropped
                .iter()
                .any(|gone| gone.table.table_name == snapshot.table_name)
                || removed
                    .iter()
                    .any(|gone| gone.table == table && gone.key == *key);
            if goes && target == table {
                continue;
            }
            let group = |names: &[String]| names == key.to_columns();
            let is_the_key = snapshots
                .iter()
                .any(|other| other.table_name == key.to_table && group(&other.key_columns));
            let no_more_unique = !is_the_key
                && indexes.iter().any(|gone| {
                    gone.table == target
                        && gone.index.unique
                        && gone.index.is_plain()
                        && group(&gone.index.columns)
                });
            let other_names = goes
                && columns.iter().any(|rename| {
                    rename.table == target && key.to_columns().contains(&rename.from.as_str())
                });
            if no_more_unique || other_names {
                return Err(Refusal::new(
                    error::KEY_COLUMNS_STILL_USED,
                    [table.as_str(), shown(key).as_str(), target.as_str()],
                )
                .about_table(&target)
                .into());
            }
        }
    }
    Ok(())
}

/// Whether `target` keeps unique together the columns `key` refers to.
fn keeps_unique(target: &ParsedSchema, key: &ParsedFk) -> bool {
    target
        .unique_groups()
        .iter()
        .any(|group| *group == key.to_columns())
}

/// The columns `key` refers to, as the model writes them.
fn shown(key: &ParsedFk) -> String {
    format!("({})", key.to_columns().join(", "))
}
