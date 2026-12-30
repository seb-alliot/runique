//! Admin router: `build_admin_router` (login, dashboard, the layers around
//! every admin page) and the model pages, `{prefix}/{resource}/list` and
//! `{prefix}/{resource}/{id}/detail`. The model pages hold only their
//! routes: authentication, the current user, `noindex` and `AdminState` come
//! from the layers `build_admin_router` wraps around them, never copied.
mod admin_env;
mod admin_view;
mod model_routes;
mod page_context;
pub use admin_view::AdminView;
pub(crate) use model_routes::refonte_router;
pub use page_context::admin_page_context;
pub(crate) use page_context::site_title;

pub mod account;
pub mod context;
pub mod crud;
pub(crate) mod dashboard;
pub mod history;
pub(crate) mod login;
pub mod path;
pub mod permission;
pub mod routes;
pub(super) mod ticked_boxes;

pub use path::AdminPaths;
pub use routes::{AdminState, build_admin_router};
