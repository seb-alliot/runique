use std::io;

use crate::{
    disk,
    struct_atomic::{AtomicStep, ItemsPath},
};

/// Puts the file at its final location. Fails if `path` exists: a creation never overwrites.
pub(crate) fn place(item: &ItemsPath) -> io::Result<AtomicStep> {
    disk::place(&item.temp_path, &item.path)?;
    Ok(AtomicStep::Placed)
}
