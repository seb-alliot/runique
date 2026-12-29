//! Runique's built-in user entity (table `eihwaz_users`).
mod authenticate;
pub mod current_user;
pub mod forms;
mod model;
pub mod runique_user;
pub use authenticate::{BuiltinUserEntity, authenticate_admin, authenticate_user};
pub use model::*;

pub use crate::auth::user::runique_user::RuniqueUser;
