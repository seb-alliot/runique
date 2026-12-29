use std::io;

use crate::{
    action::rollback,
    batch::batch_items::{ActionAtomic, AtomicStep, ItemsPath},
};

/// The file is at `path`, and nothing was there before.
pub(crate) fn run(action: &ActionAtomic, item: &ItemsPath) -> io::Result<AtomicStep> {
    match action {
        ActionAtomic::Create => Ok(AtomicStep::Done),
        ActionAtomic::Modify => Ok(AtomicStep::Done),
        ActionAtomic::Rollback => rollback::remove(item),
        ActionAtomic::Finish => super::wrong_step(),
    }
}
