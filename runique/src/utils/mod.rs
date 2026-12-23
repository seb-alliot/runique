//! Cross-cutting framework utilities: the type aliases and the helpers
//! several places call.
pub mod aliases;
mod by_field_name;
mod closest;
mod debug_templates_dirs;
mod dev_templates;
mod files_or_answer;
#[cfg(feature = "subprocess")]
mod free_port;
mod hashed;
#[cfg(test)]
mod multipart_request;
#[cfg(all(test, feature = "subprocess"))]
mod node_installed;
#[cfg(test)]
mod owned_pairs;
#[cfg(feature = "subprocess")]
mod owned_port;
mod read_text_field;
mod render_group;
#[cfg(test)]
mod response_text;
mod row_key;
mod same_line_count;
#[cfg(all(test, feature = "sqlite"))]
mod sqlite_with;
mod tera_error_template;
#[cfg(test)]
mod test_dir;
#[cfg(feature = "admin")]
mod ticked_boxes;
mod upload_failed;
#[cfg(feature = "admin")]
mod with_primary_key;
pub use aliases::*;
#[cfg(feature = "admin")]
pub(crate) use by_field_name::by_field_name;
pub(crate) use by_field_name::field_name;
pub(crate) use closest::closest;
pub(crate) use debug_templates_dirs::debug_templates_dirs;
pub(crate) use dev_templates::dev_templates;
pub(crate) use files_or_answer::files_or_answer;
#[cfg(feature = "subprocess")]
pub(crate) use free_port::free_port;
pub(crate) use hashed::hashed;
#[cfg(test)]
pub(crate) use multipart_request::multipart_request;
#[cfg(all(test, feature = "subprocess"))]
pub(crate) use node_installed::node_installed;
#[cfg(test)]
pub(crate) use owned_pairs::owned_pairs;
#[cfg(feature = "subprocess")]
pub(crate) use owned_port::{owned_connection, owned_port};
pub(crate) use read_text_field::read_text_field;
pub(crate) use render_group::render_group;
#[cfg(test)]
pub(crate) use response_text::response_text;
pub(crate) use row_key::{has_several_keys, join_key, key_fields, key_of_values};
#[cfg(feature = "admin")]
pub(crate) use row_key::{key_in_row, key_values, read_key};
pub use runique_atomic::private_file;
pub(crate) use same_line_count::same_line_count;
#[cfg(all(test, feature = "sqlite"))]
pub(crate) use sqlite_with::sqlite_with;
pub(crate) use tera_error_template::tera_error_template;
#[cfg(test)]
pub(crate) use test_dir::test_dir;
#[cfg(feature = "admin")]
pub(crate) use ticked_boxes::ticked_boxes;
pub(crate) use upload_failed::upload_failed;
#[cfg(feature = "admin")]
pub(crate) use with_primary_key::with_primary_key;
