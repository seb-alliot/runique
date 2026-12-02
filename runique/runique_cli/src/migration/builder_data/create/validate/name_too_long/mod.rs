//! Create 3.1: a name too long for the database is refused. The length
//! limit of the generated names (FK constraints, indexes), the same for
//! every engine.
mod long_names;

pub(crate) use long_names::long_names;
