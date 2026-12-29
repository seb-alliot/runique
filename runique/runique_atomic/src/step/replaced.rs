use std::io;

use crate::{
    action::rollback,
    batch::batch_items::{ActionAtomic, AtomicStep, ItemsPath},
};

pub(crate) fn run(action: &ActionAtomic, item: &ItemsPath) -> io::Result<AtomicStep> {
    match action {
        ActionAtomic::Create => super::wrong_step(),
        ActionAtomic::Modify => Ok(AtomicStep::Done),
        ActionAtomic::Rollback => rollback::restore(item),
        ActionAtomic::Finish => super::wrong_step(),
    }
}
