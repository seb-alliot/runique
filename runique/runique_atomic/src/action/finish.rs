use std::io;

use crate::{
    batch::batch_items::{AtomicStep, ItemsPath},
    disk,
};

/// The whole batch is `Done`: the backup and the temp file are no longer needed.
pub(crate) fn clean(item: &ItemsPath) -> io::Result<AtomicStep> {
    disk::remove(&item.backup_path)?;
    disk::remove(&item.temp_path)?;
    Ok(AtomicStep::Done)
}
