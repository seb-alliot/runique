//! An index: created, dropped, renamed; and what tells two indexes apart.
pub(crate) mod create;
pub(crate) mod delete;
mod index_identity;
mod parsed_index;
mod redefined;
pub(crate) mod rename;
mod sample_index;

use index_identity::index_identity;
pub use parsed_index::{ParsedCondition, ParsedIndex};
use redefined::redefined;
#[cfg(test)]
pub(crate) use sample_index::{sample_index, sample_index_on};
