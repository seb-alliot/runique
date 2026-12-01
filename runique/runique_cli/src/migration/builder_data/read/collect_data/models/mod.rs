//! Read 1.1: what the developer declares, one function per file: the
//! `.rs` files of the entities folder, the `model!{}` and the `extend!{}`
//! blocks they hold.
pub(crate) mod rust_files;

mod macro_collector;
mod parse_extend_blocks_from_source;
mod read_models;
mod scan_extend_blocks;
mod scan_models;

pub(crate) use macro_collector::MacroCollector;
pub use parse_extend_blocks_from_source::parse_extend_blocks_from_source;
pub(crate) use read_models::{ModelFile, read_models};
pub use scan_extend_blocks::scan_extend_blocks;
pub use scan_models::scan_models;

use crate::migration::{
    builder_data::read::{treat::treat_models, validate::validate_models},
    *,
};
use anyhow::{Context, Result};
use runique_i18n::tf;
use rust_files::rust_files;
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

/// The files that declare a model, as they are read, and the `extend!{}`
/// blocks as they are written.
pub(in crate::migration::builder_data::read) struct CollectModels {
    pub(in crate::migration::builder_data::read) files: Vec<ModelFile>,
    pub(in crate::migration::builder_data::read) extensions: Vec<ParsedSchema>,
}

impl CollectModels {
    /// Reads every `.rs` file of the entities folder.
    pub(in crate::migration::builder_data::read) fn collect(entities_path: &str) -> Result<Self> {
        Ok(Self {
            files: read_models(entities_path)?,
            extensions: scan_extend_blocks(entities_path)?,
        })
    }
}
