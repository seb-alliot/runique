//! Read 1.1: what the developer declares.
pub mod extend;
pub(crate) mod rust_files;
pub mod scan;

mod read_models;

pub(crate) use read_models::{ModelFile, read_models};

use crate::migration::types::ParsedSchema;
use anyhow::Result;
use scan::scan_extend_blocks;

/// The files that declare a model, as they are read, and the `extend!{}`
/// blocks as they are written.
pub(in crate::migration::data_folder::read) struct CollectModels {
    pub(in crate::migration::data_folder::read) files: Vec<ModelFile>,
    pub(in crate::migration::data_folder::read) extensions: Vec<ParsedSchema>,
}

impl CollectModels {
    /// Reads every `.rs` file of the entities folder.
    pub(in crate::migration::data_folder::read) fn collect(entities_path: &str) -> Result<Self> {
        Ok(Self {
            files: read_models(entities_path)?,
            extensions: scan_extend_blocks(entities_path)?,
        })
    }
}
