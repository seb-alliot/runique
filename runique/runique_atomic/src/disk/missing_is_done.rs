use std::io;

/// `removed`, a file or folder already missing counting as removed.
pub(crate) fn missing_is_done(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}
