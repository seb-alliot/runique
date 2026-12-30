use super::{parse_file::parse_file, *};

/// Reads every `.rs` file of `entities_path` and of its sub-folders, and the
/// `extend!{}` blocks it holds: a flat list, one `ParsedSchema` per block (several blocks can
/// target one table). `mod.rs` is left out. A file that can't be read or a
/// block that doesn't parse is noted in `unreadable`, and the reading goes
/// on.
pub(crate) fn read_extend_blocks(
    entities_path: &str,
    unreadable: &mut Vec<anyhow::Error>,
) -> Vec<ParsedSchema> {
    let mut schemas = Vec::new();
    for path in read_rust_tree(Path::new(entities_path), unreadable) {
        if path.file_name().and_then(|n| n.to_str()) == Some("mod.rs") {
            continue;
        }

        let blocks = parse_file(
            &path,
            runique_i18n::keys::cli::makemigrations::error::INVALID_EXTEND,
            parse_extend_blocks_from_source,
            unreadable,
        );
        schemas.extend(blocks.into_iter().flatten());
    }
    schemas
}
