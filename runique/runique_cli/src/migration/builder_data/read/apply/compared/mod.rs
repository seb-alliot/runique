//! What each variant compares, in what the read hands over: the tables
//! of the models with their snapshot, the extended framework tables with
//! theirs, and the enums as the database has them and as they are declared.
mod enums;
mod extensions;
mod tables;

pub(crate) use enums::compared_enums;
pub(crate) use extensions::compared_extensions;
pub(crate) use tables::compared_tables;
