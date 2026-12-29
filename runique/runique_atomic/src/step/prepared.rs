use std::io;

use crate::{
    action::{create, modify, rollback},
    batch::batch_items::{ActionAtomic, AtomicStep, ItemsPath},
};

/// The temp file is written, `path` does not hold the new content yet.
pub(crate) fn run(action: &ActionAtomic, item: &ItemsPath) -> io::Result<AtomicStep> {
    match action {
        ActionAtomic::Create => create::place(item),
        ActionAtomic::Modify => modify::replace(item),
        ActionAtomic::Rollback => undo(item),
        ActionAtomic::Finish => super::wrong_step(),
    }
}

/// `replace` may have stopped right after the backup: if one exists, the original goes back.
fn undo(item: &ItemsPath) -> io::Result<AtomicStep> {
    if item.backup_path.try_exists()? {
        rollback::restore(item)
    } else {
        rollback::remove_temp(item)
    }
}
