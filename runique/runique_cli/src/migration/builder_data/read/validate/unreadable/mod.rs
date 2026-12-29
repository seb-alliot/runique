//! Read 3.1: what can't be read, and the models that can't stand together.
mod check_unreadable;
pub(crate) mod enums_of;
mod files;
mod located;
mod models;

pub(in crate::migration::builder_data::read) use check_unreadable::ValidateUnreadable;
pub(crate) use files::validate_files;
pub(crate) use located::located;
pub(crate) use models::validate_models;
