//! The components Runique renders with, by theme (`form` for the fields of a
//! form, `admin` for its panel), and the only ways to change them: a key and
//! the new content, given to `.with_component(…)`; a block and the components
//! it is made of, given to `.with_block(…)`. In the admin, `ModelAdmin` has the
//! same two for the pages of its model alone.
mod registry;
mod replacements;
mod signature;
pub use keys::component_key::ComponentKey;
pub use registry::{Component, Implicit};
pub(crate) use registry::{all, key_of, refuse_dev_block, refuse_file};
pub use replacements::Replacements;
#[cfg(feature = "admin")]
pub(crate) use replacements::{Version, Written};
pub(crate) use signature::takes;

mod block;
mod closest;
pub mod keys;
pub(crate) mod parse;
#[cfg(feature = "admin")]
pub(crate) use block::signature;
pub use block::{BlockEntry, BlockKey, Part, named, own};
#[cfg(feature = "admin")]
pub(crate) use parse::model::is_a_version;
