//! Cross-cutting framework utilities: the type aliases and the helpers
//! several places call.
pub mod aliases;
mod files_or_answer;
mod hashed;
#[cfg(test)]
mod multipart_request;
#[cfg(test)]
mod owned_pairs;
mod read_text_field;
mod render_group;
#[cfg(test)]
mod response_text;
#[cfg(all(test, feature = "sqlite"))]
mod sqlite_with;
#[cfg(test)]
mod test_dir;
#[cfg(feature = "admin")]
mod ticked_boxes;
mod upload_failed;
#[cfg(feature = "admin")]
mod with_primary_key;
pub use aliases::*;
pub(crate) use files_or_answer::files_or_answer;
pub(crate) use hashed::hashed;
#[cfg(test)]
pub(crate) use multipart_request::multipart_request;
#[cfg(test)]
pub(crate) use owned_pairs::owned_pairs;
pub(crate) use read_text_field::read_text_field;
pub(crate) use render_group::render_group;
#[cfg(test)]
pub(crate) use response_text::response_text;
pub use runique_atomic::private_file;
#[cfg(all(test, feature = "sqlite"))]
pub(crate) use sqlite_with::sqlite_with;
#[cfg(test)]
pub(crate) use test_dir::test_dir;
#[cfg(feature = "admin")]
pub(crate) use ticked_boxes::ticked_boxes;
pub(crate) use upload_failed::upload_failed;
#[cfg(feature = "admin")]
pub(crate) use with_primary_key::with_primary_key;
