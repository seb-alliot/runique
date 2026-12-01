use super::SNAPSHOT_LENGTHS_MARKER;
use crate::migration::{generate_create_file, types::ParsedSchema};

/// An `extend!{}` snapshot: the extension columns, marked as recording lengths.
pub(crate) fn extend_snapshot_content(ext_schema: &ParsedSchema) -> String {
    format!(
        "{SNAPSHOT_LENGTHS_MARKER}\n{}",
        generate_create_file(ext_schema)
    )
}
