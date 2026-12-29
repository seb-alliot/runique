//! `migration down` 1.5: the rows a `down` leaves without a value, looked
//! for in the database as it is before anything is rolled back. The actions
//! that run before the one that needs a value are read backwards, to find
//! what it names under its present name, or not there yet.
mod rows_to_fill;
#[cfg(all(test, feature = "sqlite"))]
pub(in crate::migration::down::collect_data) mod tests;

#[cfg(test)]
use super::{Action, Undone};
#[cfg(test)]
use crate::migration::{
    down::treat::Answer,
    types::{EnumPlace, ParsedColumn},
};
pub(in crate::migration::down) use rows_to_fill::{RowsToFill, hold_text, rows_hold, rows_to_fill};
#[cfg(test)]
use sea_orm::ConnectionTrait;
