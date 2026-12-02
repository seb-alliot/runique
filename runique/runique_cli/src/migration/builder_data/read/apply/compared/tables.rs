use crate::migration::{
    builder_data::read::{ReadState, treat::adopt_lengths},
    data::table::rename::RenameTable,
    types::ParsedSchema,
    utils::snapshot_of,
};

/// The tables of the models that have a snapshot, each with it: the one of
/// its name, or of the name it had before one of `renamed`. A snapshot that
/// doesn't record its lengths takes the model's: upgrading never produces a
/// length migration on its own. The snapshot keeps the name it has.
pub(crate) fn compared_tables<'a>(
    state: &'a ReadState,
    renamed: &[RenameTable],
) -> Vec<(ParsedSchema, &'a ParsedSchema)> {
    let sides: Vec<_> = renamed.iter().map(RenameTable::sides).collect();
    state
        .models
        .iter()
        .filter_map(|schema| {
            let snapshot = snapshot_of(&schema.table_name, &state.snapshots, &sides, |known| {
                &known.table_name
            })?;
            let mut previous = snapshot.clone();
            if state
                .snapshots_without_lengths
                .contains(&snapshot.table_name)
            {
                adopt_lengths(&mut previous, schema);
            }
            Some((previous, schema))
        })
        .collect()
}
