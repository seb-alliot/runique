use std::{fs, path::Path};

use anyhow::Result;

use crate::migration::utils::lib_file::{lib_path, parse_lib_state};

/// The migration modules `lib.rs` declares; none when the file doesn't exist.
pub(crate) fn lib_modules(migrations_path: &str) -> Result<Vec<String>> {
    let lib = lib_path(migrations_path);
    if !Path::new(&lib).exists() {
        return Ok(Vec::new());
    }
    Ok(parse_lib_state(&fs::read_to_string(&lib)?).mods)
}
