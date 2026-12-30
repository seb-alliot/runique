//! The typed gate: every operation asks it for a proof, every guarded write
//! needs that proof: the admin's and `save_as`'s alike, with or without the
//! `admin` feature.
//!
//! Three levels, in this order; any "no" gives the same [`Refusal`]:
//! 1. Runique's floor (framework tables, secrets, superuser accounts): not configurable;
//! 2. the user's rights, by rank or groups ([`CrudAction`]);
//! 3. the developer's business rules, which can only restrict.
//!
//! A delete the database blocks because other rows still point at it is the
//! one refusal whose sentence differs: it says so, and names neither those
//! rows nor how many. The caller's rights do not change that sentence.
//!
//! Only this module builds an [`Authorized`]: its constructor is
//! `pub(in crate::auth::gate)`, so a shortcut elsewhere in Runique shows up
//! as a visibility change in review instead of a quiet call.
mod admin_constraint;
pub(crate) use admin_constraint::AdminConstraint;

pub mod account;
pub mod decision;
mod error;
pub(crate) use error::GateError;
#[cfg(test)]
pub(crate) mod test_support;
pub mod write;

pub use decision::check::{GateCtx, authorize_create, authorize_row};
pub use decision::operation::{
    AdminOperation, Create, Delete, List, ResetPassword, Update, View, WritesRow,
};
pub use decision::proof::{Authorized, Guarded, ReadableIds, WritesLinks};
pub use decision::refusal::Refusal;
pub use decision::rights::{Crud, CrudAction, Scope};

/// Every right an account can hold, against every operation, on the three
/// engines.
#[cfg(all(test, feature = "admin", feature = "sqlite"))]
#[path = "tests/rights_matrix/mod.rs"]
mod rights_matrix;
