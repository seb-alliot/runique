//! Framework errors, one file per subject: `BuildError` (the start), `RuniqueError` (the cause),
//! `AppError` (the response), `ErrorContext` (what the page shows), and what the debug page reads.
pub mod constants;
pub mod debug;
pub mod types;
pub(crate) use debug::debug_templates_dirs;
pub use debug::error_context::*;
pub use debug::page_source::*;
pub use debug::request_snapshot::*;
pub use types::app_error::*;
pub use types::build_error::*;
pub(crate) use types::payload_too_large::{FrameworkTooLarge, too_large};
pub use types::runique_error::*;
