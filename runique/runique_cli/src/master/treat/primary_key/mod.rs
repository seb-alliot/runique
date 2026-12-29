//! Master 2.2: the type `Pk` stands for in the project, from its features.
mod pk_of;
mod project_primary_key;

pub(in crate::master) use pk_of::pk_of;
pub(in crate::master) use project_primary_key::TreatPrimaryKey;
