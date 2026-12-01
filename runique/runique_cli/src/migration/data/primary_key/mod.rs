//! The primary key of a table: its column in a CREATE TABLE; what differs
//! from the one its snapshot recorded, and the refusal of that change.
mod check;
mod find;
mod write;

pub(crate) use check::check;
pub use find::find;
pub(crate) use write::write;
