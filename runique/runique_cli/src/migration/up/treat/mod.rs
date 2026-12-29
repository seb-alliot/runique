//! `migration up` 2: the migration crate is launched, where the CLI of
//! SeaORM applies. Its two cases are not written yet.
mod compensation;
mod launch_up;
mod transaction;

pub(in crate::migration::up) use launch_up::treat;
