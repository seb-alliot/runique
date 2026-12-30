use std::path::Path;

use super::{parse_file::parse_file, read_rust_tree::read_rust_tree};
use crate::migration::builder_data::read::treat::{ParsedModel, parse_model_from_source};

/// A file of the entities folder, or of one of its sub-folders, that
/// declares a model.
pub(crate) struct ModelFile {
    /// The name of the file without `.rs`: the entity module a `belongs_to`
    /// names.
    pub(crate) module: String,
    pub(crate) model: ParsedModel,
}

/// Reads every `.rs` file of `entities_path` and of its sub-folders, and the
/// `model!{}` it holds. `mod.rs` and a file without a model are left out. A file that can't be
/// read or a model that doesn't parse is noted in `unreadable`, and the
/// reading goes on.
pub(crate) fn read_models(
    entities_path: &str,
    unreadable: &mut Vec<anyhow::Error>,
) -> Vec<ModelFile> {
    let mut files = Vec::new();
    for path in read_rust_tree(Path::new(entities_path), unreadable) {
        let Some(module) = path.file_stem().and_then(|n| n.to_str()) else {
            continue;
        };
        if module == "mod" {
            continue;
        }

        let model = parse_file(
            &path,
            runique_i18n::keys::cli::makemigrations::error::INVALID_MODEL,
            parse_model_from_source,
            unreadable,
        );
        if let Some(model) = model.flatten() {
            files.push(ModelFile {
                module: module.to_string(),
                model,
            });
        }
    }
    files
}
