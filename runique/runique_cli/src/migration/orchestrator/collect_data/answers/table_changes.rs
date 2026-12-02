use super::Diff;
use crate::migration::types::{Changes, TableChange, TableRenames};

/// What the variants answered for the table `table`, as the `Changes` its
/// file is still written from.
pub(super) fn table_changes(table: &str, diff: &Diff) -> Changes {
    Changes {
        table_name: table.to_string(),
        added_columns: diff
            .create
            .columns()
            .into_iter()
            .filter(|created| created.table == table)
            .map(|created| created.column)
            .collect(),
        dropped_columns: diff
            .delete
            .columns()
            .into_iter()
            .filter(|deleted| deleted.table == table)
            .map(|deleted| deleted.column)
            .collect(),
        modified_columns: diff.update.modified(table),
        renamed_columns: diff
            .rename
            .columns()
            .into_iter()
            .filter(|renamed| renamed.table == table)
            .map(|renamed| (renamed.from, renamed.to))
            .collect(),
        renames: TableRenames {
            from: diff
                .rename
                .tables()
                .into_iter()
                .find(|renamed| renamed.to == table)
                .map(|renamed| renamed.from),
            keys: diff
                .rename
                .keys()
                .into_iter()
                .filter(|renamed| renamed.table == table)
                .map(|renamed| renamed.key)
                .collect(),
            indexes: diff
                .rename
                .indexes()
                .into_iter()
                .filter(|renamed| renamed.table == table)
                .map(|renamed| (renamed.from, renamed.to))
                .collect(),
        },
        added_fks: diff
            .create
            .keys()
            .into_iter()
            .filter(|created| created.table == table)
            .map(|created| created.key)
            .collect(),
        dropped_fks: diff
            .delete
            .keys()
            .into_iter()
            .filter(|deleted| deleted.table == table)
            .map(|deleted| deleted.key)
            .collect(),
        added_indexes: diff
            .create
            .indexes()
            .into_iter()
            .filter(|created| created.table == table)
            .map(|created| created.index)
            .collect(),
        dropped_indexes: diff
            .delete
            .indexes()
            .into_iter()
            .filter(|deleted| deleted.table == table)
            .map(|deleted| deleted.index)
            .collect(),
        table: TableChange::Altered,
    }
}
