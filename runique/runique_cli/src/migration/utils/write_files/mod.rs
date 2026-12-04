use std::io;

use crate::atomic::AtomicBuilder;

/// Runs the batch: its files are written all or nothing.
pub(crate) fn write_files(batch: AtomicBuilder) -> io::Result<()> {
    batch.start()
}
