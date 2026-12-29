//! Repairs the batch a power cut left unfinished.
use std::{io, path::Path};

use super::{examine_files::examine, journal_file::NAME};
use crate::disk;

/// Whether a batch was cut short in `dir` and still waits to be repaired.
/// For a command that reads the folder without writing in it: it can refuse
/// to go on, and leave the repair to the command that wrote.
pub fn interrupted(dir: &Path) -> bool {
    dir.join(NAME).exists()
}

/// Repairs the batch a power cut interrupted in `dir`, if there is one: the
/// project is put back as it was, or, when every file was already in place,
/// the cleanup is finished. Returns whether there was anything to repair.
///
/// To call before anything reads the folder: what follows then works on a
/// project that is whole. A repair that fails keeps the journal, so the next
/// call starts it again.
///
/// The repair only knows the states an interrupted batch can leave. Anything
/// else means someone has been there since: it then touches nothing and
/// returns every file that does not match, one per line, for the command to
/// show. Choosing between a file edited by hand and its original is not the
/// repair's call.
pub fn recover_from(dir: &Path) -> io::Result<bool> {
    recover_from_both(dir, None)
}

/// [`recover_from`], for a command whose batches may name files of a second
/// folder (`AtomicBuilder::beside`): `beside` is that folder, as the command
/// has it now.
pub fn recover_from_both(dir: &Path, beside: Option<&Path>) -> io::Result<bool> {
    let Some(mut repair) = examine(dir, beside)? else {
        return Ok(false);
    };
    for backup in &repair.spare_backups {
        disk::remove(backup)?;
    }
    if repair.placed {
        repair.manager.finish()?;
    } else {
        repair.manager.undo()?;
    }
    Ok(true)
}
