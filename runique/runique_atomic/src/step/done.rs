use std::io;

use crate::{
    action::{finish, rollback},
    batch::batch_items::{ActionAtomic, AtomicStep, ItemsPath},
};

/// The file is at its final location. Only `Finish` still removes anything.
pub(crate) fn run(action: &ActionAtomic, item: &ItemsPath) -> io::Result<AtomicStep> {
    match action {
        ActionAtomic::Create => Ok(AtomicStep::Done),
        ActionAtomic::Modify => Ok(AtomicStep::Done),
        ActionAtomic::Rollback => undo(item),
        ActionAtomic::Finish => finish::clean(item),
    }
}

/// A backup means there was an original: put it back.
fn undo(item: &ItemsPath) -> io::Result<AtomicStep> {
    if item.backup_path.try_exists()? {
        rollback::restore(item)
    } else {
        rollback::remove(item)
    }
}
