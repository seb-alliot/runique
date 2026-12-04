use anyhow::Result;

use crate::migration::{scan_models, types::ParsedSchema};

pub fn scan_entities(entities_path: &str) -> Result<Vec<ParsedSchema>> {
    Ok(scan_models(entities_path)?.schemas)
}
