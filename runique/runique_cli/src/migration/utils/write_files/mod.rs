use std::io;

use crate::atomic::AtomicBuilder;

pub(crate) fn write_files(batch: AtomicBuilder) -> io::Result<()> {
    batch.start()
}
