//! A batch of files written all or nothing: each file is prepared beside its
//! target, placed, and the whole batch is undone on the first failure. With a
//! journal, a batch the power cut short is repaired at the next start.
//!
//! Written for the Runique framework (`runique new`, `makemigrations`,
//! `migration up`, uploaded files).
mod action;
mod disk;
mod journal;
mod step;

pub use batch::batch_items::{AtomicBuilder, SourceItems};
pub use disk::{private_file, remove};
pub use journal::{interrupted, recover_from, recover_from_both};

mod batch;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
#[cfg(test)]
pub(crate) mod tests;
