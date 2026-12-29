//! App module: `RuniqueAppBuilder` constructor, final `RuniqueApp` application, build errors, and staging.
pub mod builder;
pub mod runique_app;
pub mod staging;

pub use builder::RuniqueAppBuilder;
pub use runique_app::RuniqueApp;
pub use staging::{CoreStaging, MiddlewareStaging, StaticStaging};

pub use crate::errors::types::build_error::{BuildError, BuildFailure, CheckError, CheckReport};
