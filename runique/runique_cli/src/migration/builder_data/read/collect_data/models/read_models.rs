use std::{fs, path::Path};

use anyhow::Context;

use super::read_rust_tree::read_rust_tree;
use crate::{
    migration::builder_data::read::treat::{ParsedModel, parse_model_from_source},
    utils::Refusal,
};

/// A file of the entities folder, or of one of its sub-folders, that
/// declares a model.
pub(crate) struct ModelFile {
    /// The name of the file without `.rs`: the entity module a `belongs_to`
    /// names.
    pub(crate) module: String,
    /// The file, as it is shown: two files of one `module` are refused by it.
    pub(crate) path: String,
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

        let source = match fs::read_to_string(&path).with_context(|| {
            Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                [path.display()],
            )
            .about_file(path.display())
        }) {
            Ok(source) => source,
            Err(reason) => {
                unreadable.push(reason);
                continue;
            }
        };

        match parse_model_from_source(&source).with_context(|| {
            Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::INVALID_MODEL,
                [path.display()],
            )
            .about_file(path.display())
        }) {
            Ok(Some(model)) => files.push(ModelFile {
                module: module.to_string(),
                path: path.display().to_string(),
                model,
            }),
            Ok(None) => {}
            Err(reason) => unreadable.push(reason),
        }
    }
    files
}
