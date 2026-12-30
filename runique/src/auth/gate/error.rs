//! What stops an operation of the gate: its refusal, or the database.
use sea_orm::DbErr;

use super::decision::refusal::{Refusal, RefusalReason};

/// Kept apart all the way to the page: a refusal is shown with its sentence,
/// a failure of the database is logged and never shown as is.
#[derive(Debug)]
pub(crate) enum GateError {
    Refused(Refusal),
    Db(DbErr),
}

impl From<Refusal> for GateError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<RefusalReason> for GateError {
    #[track_caller]
    fn from(reason: RefusalReason) -> Self {
        Self::Refused(Refusal::new(reason))
    }
}

impl From<DbErr> for GateError {
    fn from(error: DbErr) -> Self {
        Self::Db(error)
    }
}

#[cfg(feature = "admin")]
impl GateError {
    /// The sentence a page shows: the refusal's, or the general one when the
    /// database failed, its error going to `log`.
    pub(crate) fn sentence(self, log: impl FnOnce(&DbErr)) -> String {
        match self {
            Self::Refused(refusal) => refusal.message(),
            Self::Db(error) => {
                log(&error);
                Refusal::new(RefusalReason::WriteFailed).message()
            }
        }
    }
}

#[cfg(all(test, feature = "admin"))]
#[path = "tests/error.rs"]
mod tests;
