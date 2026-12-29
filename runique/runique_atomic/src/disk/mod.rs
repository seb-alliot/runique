//! What a batch does on the disk, one file at a time.
mod directories;
mod missing_is_done;
pub mod private_file;
mod remove_file;
mod write_file;
pub(crate) use directories::{create_dirs, remove_dir};
pub(crate) use missing_is_done::missing_is_done;
pub use remove_file::remove;
pub(crate) use write_file::{place, same, sync_dir, write_temp};
