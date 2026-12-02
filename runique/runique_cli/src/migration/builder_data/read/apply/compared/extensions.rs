use crate::migration::{builder_data::read::ReadState, types::ParsedSchema};

/// The extended framework tables, each with its snapshot when it has one:
/// the blocks the project declares, then every table whose block was
/// removed since its columns were applied. That one is compared as a block
/// without a field: every column it added becomes a column to drop.
pub(crate) fn compared_extensions(state: &ReadState) -> Vec<(Option<&ParsedSchema>, ParsedSchema)> {
    let mut blocks: Vec<ParsedSchema> = state.extensions.clone();
    for snapshot in &state.extension_snapshots {
        if !blocks
            .iter()
            .any(|block| block.table_name == snapshot.table_name)
        {
            blocks.push(ParsedSchema {
                table_name: snapshot.table_name.clone(),
                ..Default::default()
            });
        }
    }
    blocks
        .into_iter()
        .map(|block| {
            let snapshot = state
                .extension_snapshots
                .iter()
                .find(|snapshot| snapshot.table_name == block.table_name);
            (snapshot, block)
        })
        .collect()
}
