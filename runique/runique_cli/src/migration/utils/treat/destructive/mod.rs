//! The treatment of the destructive elements, shared by `makemigrations`
//! and `migration down`.
mod apply;
mod collect_data;
pub(crate) mod treat;
pub(crate) mod validate;
