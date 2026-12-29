//! Read 1.1: what the developer declares, one function per file: the
//! `.rs` files of the entities folder and of its sub-folders, the
//! `model!{}` and the `extend!{}` blocks they hold.
mod collect_models;
pub(crate) mod entities_folder;
mod macro_collector;
mod parse_extend_blocks_from_source;
mod read_extend_blocks;
mod read_models;
pub(crate) mod read_rust_files;
pub(crate) mod read_rust_tree;
pub(crate) mod rust_files;
pub(crate) mod rust_tree;
mod scan_extend_blocks;
mod scan_models;

use crate::migration::{
    builder_data::read::{treat::treat_models, validate::validate_models},
    utils::read_or_refuse,
    *,
};
use anyhow::{Context, Result};
pub(in crate::migration::builder_data::read) use collect_models::CollectModels;
pub use collect_models::ScannedEntities;
pub(crate) use entities_folder::EntitiesFolder;
pub(crate) use macro_collector::MacroCollector;
pub use parse_extend_blocks_from_source::parse_extend_blocks_from_source;
pub(crate) use read_extend_blocks::read_extend_blocks;
pub(crate) use read_models::{ModelFile, read_models};
use read_rust_tree::read_rust_tree;
pub use scan_extend_blocks::scan_extend_blocks;
pub use scan_models::scan_models;
use std::{fs, path::Path};
