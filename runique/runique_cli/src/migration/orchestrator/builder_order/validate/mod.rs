//! BuilderOrder 3: the plan checked against the developer's choices: the
//! question per table, a table refused set aside and the plan worked out
//! again without it, then what can't run with `up` refused.
mod check_order;
mod destructive;
mod index_support;
mod key_targets;
mod not_indexed;
mod postgres_only;

use super::*;
pub(in crate::migration::orchestrator) use check_order::ValidateOrder;
pub(crate) use destructive::Followed;
