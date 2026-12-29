use std::io;

use crate::{
    batch::batch_items::{AtomicStep, ItemsPath},
    disk,
};

/// Puts the file at its final location. Fails if `path` exists: a creation never overwrites.
pub(crate) fn place(item: &ItemsPath) -> io::Result<AtomicStep> {
    disk::place(&item.temp_path, &item.path)?;
    Ok(AtomicStep::Placed)
}
