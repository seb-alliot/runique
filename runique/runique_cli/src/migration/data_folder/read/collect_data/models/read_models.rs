use super::rust_files::rust_files;
use crate::migration::data_folder::read::treat::model::{ParsedModel, parse_model_from_source};
use anyhow::{Context, Result};
use runique_i18n::tf;
use std::{fs, path::Path};

/// A file of the entities folder that declares a model.
pub(crate) struct ModelFile {
    /// The name of the file without `.rs`: the entity module a `belongs_to`
    /// names.
    pub(crate) module: String,
    pub(crate) model: ParsedModel,
}

/// Reads every `.rs` file of `entities_path` and the `model!{}` it holds.
/// `mod.rs` and a file without a model are left out. A file that can't be
/// read or a model that doesn't parse is an error.
pub(crate) fn read_models(entities_path: &str) -> Result<Vec<ModelFile>> {
    let mut files = Vec::new();
    for path in rust_files(Path::new(entities_path))? {
        let Some(module) = path.file_stem().and_then(|n| n.to_str()) else {
            continue;
        };
        if module == "mod" {
            continue;
        }

        let source = fs::read_to_string(&path).with_context(|| {
            tf(
                runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                &[path.display()],
            )
        })?;

        if let Some(model) = parse_model_from_source(&source).with_context(|| {
            tf(
                runique_i18n::keys::cli::makemigrations::error::INVALID_MODEL,
                &[path.display()],
            )
        })? {
            files.push(ModelFile {
                module: module.to_string(),
                model,
            });
        }
    }
    Ok(files)
}
