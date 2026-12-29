//! RuniqueAppBuilder: collection phase, stores configuration without executing it.
mod app_builder;
pub use app_builder::RuniqueAppBuilder;

mod build;
mod checks;
mod routes;
mod start;
pub mod state;
mod static_files;
#[cfg(feature = "subprocess")]
mod subprocess;
mod templates;
