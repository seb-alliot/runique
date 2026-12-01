//! Scanning the entities directory for `model!{}` and `extend!{}` declarations.
mod scan_entities;
mod scan_extend_blocks;
mod scan_models;

use crate::migration::{
    data_folder::read::{
        collect_data::read_models, treat::treat_models, validate::validate_models,
    },
    steps::parser::files::rust_files::rust_files,
    *,
};
use anyhow::{Context, Result};
use runique_i18n::tf;
use std::{fs, path::Path};

/// What the entities directory declares: the tables to migrate, and the
/// tables of the models declared `managed: false`, list tables included.
pub struct ScannedEntities {
    pub schemas: Vec<ParsedSchema>,
    pub paused: Vec<String>,
    /// What the managed models declare with `renamed_from`: (former table,
    /// table). Declared only: which ones hold is decided against the snapshots.
    pub renames: Vec<(String, String)>,
}

pub use crate::migration::data_folder::read::treat::merge_extend_schemas;
pub use scan_entities::scan_entities;
pub use scan_extend_blocks::scan_extend_blocks;
pub use scan_models::scan_models;
