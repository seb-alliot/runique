//! What the crate's own tests share.
mod multipart_request;
#[cfg(feature = "subprocess")]
mod node_installed;
mod owned_pairs;
mod response_text;
#[cfg(feature = "sqlite")]
mod sqlite_with;
mod test_dir;

pub(crate) use multipart_request::multipart_request;
#[cfg(feature = "subprocess")]
pub(crate) use node_installed::node_installed;
pub(crate) use owned_pairs::owned_pairs;
pub(crate) use response_text::response_text;
#[cfg(feature = "sqlite")]
pub(crate) use sqlite_with::sqlite_with;
pub(crate) use test_dir::test_dir;
