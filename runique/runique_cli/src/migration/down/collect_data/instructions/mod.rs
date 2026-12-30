//! `migration down` 1.4: what the `down` of each migration to roll back does
//! to the tables, the columns and the enums whose rows may need a value, and
//! what the migration leaves in the files of the project.
mod action;
mod down_visitor;
mod taken_back;
mod undone_migrations;

pub(in crate::migration::down) use action::Action;
pub(in crate::migration::down) use taken_back::{LeftInFiles, TakenBack, taken_back};
pub(in crate::migration::down) use undone_migrations::{Undone, undone};
