use crate::atomic::AtomicBuilder;
use std::io;

pub(crate) fn write_files(batch: AtomicBuilder) -> io::Result<()> {
    batch.start()
}
