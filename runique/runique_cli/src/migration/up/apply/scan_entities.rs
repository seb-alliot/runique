use crate::migration::{scan_models, types::ParsedSchema};
use anyhow::Result;

pub fn scan_entities(entities_path: &str) -> Result<Vec<ParsedSchema>> {
    Ok(scan_models(entities_path)?.schemas)
}
