//! Read 1.1: what the developer declares, one function per file: the
//! `.rs` files of the entities folder and of its sub-folders, the
//! `model!{}` and the `extend!{}` blocks they hold.
pub(crate) mod entities_folder;
pub(crate) mod read_rust_files;
pub(crate) mod read_rust_tree;
pub(crate) mod rust_files;
pub(crate) mod rust_tree;

mod macro_collector;
mod parse_extend_blocks_from_source;
mod read_extend_blocks;
mod read_models;
mod scan_extend_blocks;
mod scan_models;

use std::{fs, path::Path};

use anyhow::{Context, Result};
pub(crate) use entities_folder::EntitiesFolder;
pub(crate) use macro_collector::MacroCollector;
pub use parse_extend_blocks_from_source::parse_extend_blocks_from_source;
pub(crate) use read_extend_blocks::read_extend_blocks;
pub(crate) use read_models::{ModelFile, read_models};
use read_rust_tree::read_rust_tree;
pub use scan_extend_blocks::scan_extend_blocks;
pub use scan_models::scan_models;

use crate::migration::{
    builder_data::read::{treat::treat_models, validate::validate_models},
    utils::read_or_refuse,
    *,
};

/// What the entities directory declares: the tables to migrate, and the
/// tables of the models declared `managed: false`, list tables included.
pub struct ScannedEntities {
    pub schemas: Vec<ParsedSchema>,
    pub paused: Vec<String>,
    /// What the managed models declare with `changed_from`, from the former
    /// table to the table. Declared only: which ones hold is decided against
    /// the snapshots.
    pub renames: Vec<NameChange>,
}

/// The files that declare a model, as they are read, the `extend!{}`
/// blocks as they are written, and why what could not be read wasn't.
pub(in crate::migration::builder_data::read) struct CollectModels {
    pub(in crate::migration::builder_data::read) files: Vec<ModelFile>,
    pub(in crate::migration::builder_data::read) extensions: Vec<ParsedSchema>,
    /// The folder itself: its `mod.rs` and its files.
    pub(in crate::migration::builder_data::read) folder: EntitiesFolder,
    /// In the order of the reading. Refused by the validation, not here.
    pub(in crate::migration::builder_data::read) unreadable: Vec<anyhow::Error>,
}

impl CollectModels {
    /// Reads every `.rs` file of the entities folder. Nothing is refused
    /// here: what can't be read is noted.
    pub(in crate::migration::builder_data::read) fn collect(entities_path: &str) -> Self {
        let mut unreadable = Vec::new();
        let files = read_models(entities_path, &mut unreadable);
        let extensions = read_extend_blocks(entities_path, &mut unreadable);
        let folder = EntitiesFolder::read(entities_path, &mut unreadable);
        Self {
            files,
            extensions,
            folder,
            unreadable,
        }
    }
}
