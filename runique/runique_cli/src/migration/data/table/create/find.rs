use super::CreateTable;
use crate::migration::{data::table::rename::RenameTable, types::ParsedSchema, utils::snapshot_of};

/// The tables of the models Runique has not migrated yet, under their name
/// or under the one they had before one of `renamed`: each is created with
/// its columns, its keys and its indexes, in the order of `schemas`.
pub(crate) fn find(
    schemas: &[ParsedSchema],
    snapshots: &[ParsedSchema],
    renamed: &[RenameTable],
) -> Vec<CreateTable> {
    let sides: Vec<_> = renamed.iter().map(RenameTable::sides).collect();
    schemas
        .iter()
        .filter(|schema| {
            snapshot_of(&schema.table_name, snapshots, &sides, |known| {
                &known.table_name
            })
            .is_none()
        })
        .map(|schema| CreateTable {
            table: schema.clone(),
        })
        .collect()
}
