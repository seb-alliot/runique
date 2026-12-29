//! Staging steps: progressive configuration of the app before `build()` (core, middlewares, static files). The admin and the subprocesses have theirs beside their module.
pub mod core_staging;
mod middleware_stack;
pub mod middleware_staging;
mod shared_route;
pub mod static_staging;

pub use core_staging::CoreStaging;

pub use middleware_staging::MiddlewareStaging;
pub use static_staging::StaticStaging;
