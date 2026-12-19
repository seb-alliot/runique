use super::RenameTable;
use crate::migration::{
    builder_data::read::treat::NameChange, types::ParsedSchema, utils::valid_renames,
};

/// The declared renames that hold (`valid_renames`) between the `snapshots`
/// and the models (`schemas`). A table of `paused` stays as it is: it keeps
/// its name.
pub(crate) fn find(
    declared: &[NameChange],
    schemas: &[ParsedSchema],
    paused: &[String],
    snapshots: &[ParsedSchema],
) -> Vec<RenameTable> {
    let named = |tables: &[ParsedSchema], name: &str| tables.iter().any(|t| t.table_name == name);
    valid_renames(
        declared
            .iter()
            .filter(|change| !paused.contains(&change.from))
            .map(|change| (change.from.clone(), change.to.clone())),
        |table| named(snapshots, table),
        |table| named(schemas, table) || paused.iter().any(|name| name == table),
    )
    .into_iter()
    .map(|(from, to)| RenameTable { from, to })
    .collect()
}
