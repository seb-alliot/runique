//! Create 3.1: a name too long for the database is refused. The length
//! limit of the generated names (FK constraints, indexes), the same for
//! every engine.
mod check_identifier_lengths;
mod collect_long_identifier_messages;

pub(crate) use check_identifier_lengths::check_identifier_lengths;
pub use collect_long_identifier_messages::collect_long_identifier_messages;
