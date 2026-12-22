//! Staging steps: progressive configuration of the app before `build()` (core, middlewares, admin, static, CSP).
#[cfg(feature = "admin")]
pub mod admin;
mod applicator;
pub mod core;
pub mod middleware;
mod shared_route;
pub mod statics;
#[cfg(feature = "subprocess")]
pub mod subprocess;

pub use core::CoreStaging;

#[cfg(feature = "admin")]
pub use admin::AdminStaging;
pub use middleware::MiddlewareStaging;
pub use statics::StaticStaging;
#[cfg(feature = "subprocess")]
pub use subprocess::SubProcessStaging;
