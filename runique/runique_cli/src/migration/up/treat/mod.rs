//! `migration up` 2: the migration crate is launched, where the CLI of
//! SeaORM applies. What takes a failed run back is in `utils::launch`
//! (transaction) and `builder_rollback::mysql` (MySQL).
mod launch_up;

pub(in crate::migration::up) use launch_up::treat;
