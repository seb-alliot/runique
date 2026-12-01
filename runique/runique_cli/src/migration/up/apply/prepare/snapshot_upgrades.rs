use super::{extend_snapshot_content, generate_snapshot_file};
use crate::migration::{
    extend_snapshot_file_path, snapshot_file_path,
    types::{Changes, ParsedSchema},
};

/// Snapshots written before column lengths were recorded, for tables this
/// run doesn't otherwise touch: rewritten once with the model's lengths, so
/// later length changes are diffed instead of adopted forever. No migration.
/// What the read found says which they are: `without_lengths` for the
/// tables of the models, `extensions_without_lengths` for the extended ones.
pub(crate) fn snapshot_upgrades(
    extensions: &[ParsedSchema],
    schemas: &[ParsedSchema],
    main_changes: &[Changes],
    extend_planned: &[(ParsedSchema, Changes)],
    migrations_path: &str,
    without_lengths: &[String],
    extensions_without_lengths: &[String],
) -> Vec<(String, String)> {
    let mut upgrades = Vec::new();
    for schema in schemas {
        if without_lengths.contains(&schema.table_name)
            && !main_changes
                .iter()
                .any(|c| c.table_name == schema.table_name)
        {
            upgrades.push((
                snapshot_file_path(migrations_path, &schema.table_name),
                generate_snapshot_file(schema),
            ));
        }
    }
    for ext_schema in extensions {
        if extensions_without_lengths.contains(&ext_schema.table_name)
            && !extend_planned
                .iter()
                .any(|(s, _)| s.table_name == ext_schema.table_name)
        {
            upgrades.push((
                extend_snapshot_file_path(migrations_path, &ext_schema.table_name),
                extend_snapshot_content(ext_schema),
            ));
        }
    }
    upgrades
}
