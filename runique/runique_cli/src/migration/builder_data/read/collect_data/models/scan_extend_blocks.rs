use super::*;

/// Scans all `.rs` files in the `entities_path` directory and collects
/// all found `extend!{}` blocks. Returns a flat list of `ParsedSchema`
/// (one per block — multiple blocks can target the same table).
///
/// Two steps of the read, one after the other: the files are read
/// (`read_extend_blocks`), then what could not be read is refused
/// (`validate_files`).
pub fn scan_extend_blocks(entities_path: &str) -> Result<Vec<ParsedSchema>> {
    let mut unreadable = Vec::new();
    let blocks = read_extend_blocks(entities_path, &mut unreadable);
    validate_files(unreadable)?;
    Ok(blocks)
}
