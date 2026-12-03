use crate::migration::builder_data::{create::CreateAnswer, delete::DeleteAnswer, read::ReadState};

/// The next table whose file depends on a table set aside in this run
/// (`paused`), with the table it depends on: it follows into the pause.
///
/// - a table dropped that a paused table still references, by the snapshot
///   that table keeps: its drop would fail;
/// - a table created, or given a key, toward the new name of a paused
///   rename: that name doesn't exist, the table keeps its former one.
pub(crate) fn follows_pause(
    paused: &[String],
    state: &ReadState,
    create: &CreateAnswer,
    delete: &DeleteAnswer,
) -> Option<(String, String)> {
    let dropped = delete.tables();
    for on in paused {
        let snapshot = state.snapshots.iter().find(|s| s.table_name == *on);
        if let Some(snapshot) = snapshot
            && let Some(key) = snapshot.foreign_keys.iter().find(|key| {
                key.to_table != *on
                    && dropped
                        .iter()
                        .any(|deleted| deleted.table.table_name == key.to_table)
            })
        {
            return Some((key.to_table.clone(), on.clone()));
        }
        let renamed_away = snapshot.is_none() && state.renames.iter().any(|c| c.to == *on);
        if !renamed_away {
            continue;
        }
        let created = create.tables().into_iter().find(|created| {
            created
                .table
                .foreign_keys
                .iter()
                .any(|key| key.to_table == *on)
        });
        if let Some(created) = created {
            return Some((created.table.table_name, on.clone()));
        }
        if let Some(key) = create
            .keys()
            .into_iter()
            .find(|key| key.key.to_table == *on)
        {
            return Some((key.table, on.clone()));
        }
    }
    None
}
