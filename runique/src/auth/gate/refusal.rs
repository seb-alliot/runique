//! One answer for every refusal. "Doesn't exist", "out of the parent", "no
//! right", "protected account" look the same from outside, so ids can't be
//! enumerated; the reason only goes to the logs.
//!
//! A delete the database blocks because other rows still point at this one
//! is the exception (`RefusalReason::LinkedRecords`). The sentence names
//! neither those rows nor how many, and the caller's rights do not change it.
use crate::translation::t;

#[derive(Debug)]
pub struct Refusal {
    /// Logged when the refusal is made; kept on the value for the tests only.
    #[cfg(test)]
    reason: RefusalReason,
    /// Set only for [`RefusalReason::LinkedRecords`]. Production keeps this
    /// flag rather than the reason, so the shown sentence can differ while
    /// every other refusal stays indistinguishable.
    linked: bool,
}

/// Never shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefusalReason {
    NoRight,
    NotOwner,
    /// The user's rank manages no account.
    RankTooLow,
    /// A rank flag on `write::insert` or `write::update`. A rank change goes
    /// through `set_rank`, which keeps the ceiling, the last dirigeant, the
    /// groups and the history. Never shown apart from the other refusals.
    RankNotWritable,
    /// A lookup the decision needed failed: refused, never let through.
    LookupFailed,
    /// A guarded write touched no row: it changed between the gate and the
    /// write (owner, rank), it is out of the user's rank, or it no longer exists.
    StaleRow,
    /// A client-sent id (foreign key, many-to-many target) the user can't read.
    UnreadableTarget,
    /// The database refused the write.
    WriteFailed,
    /// A delete blocked because other rows still reference this one.
    /// Shown on its own: see [`Refusal::message`].
    LinkedRecords,
    /// No row read: missing, out of the user's read scope, or a malformed id.
    /// The scoped read can't tell which, and doesn't need to.
    NotFound,
    /// The table right without any readable column beyond the key.
    NoReadableColumn,
    /// A gated write handed the handler's transaction: the gate reads and
    /// writes through the connection only.
    InTransaction,
}

impl Refusal {
    pub(crate) fn new(reason: RefusalReason) -> Self {
        tracing::info!(?reason, "admin action refused");
        Self {
            #[cfg(test)]
            reason,
            linked: matches!(reason, RefusalReason::LinkedRecords),
        }
    }

    #[cfg(test)]
    pub(crate) fn reason(&self) -> &RefusalReason {
        &self.reason
    }

    /// The message shown. Every reason shares one sentence, except a delete
    /// blocked by rows that still point here.
    pub fn message(&self) -> String {
        if self.linked {
            t(runique_i18n::keys::framework::forms::error::DELETE_LINKED).into_owned()
        } else {
            t(runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED).into_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_shows_the_same_message() {
        let messages: Vec<String> = [
            RefusalReason::NoRight,
            RefusalReason::NotOwner,
            RefusalReason::RankTooLow,
            RefusalReason::RankNotWritable,
            RefusalReason::LookupFailed,
            RefusalReason::StaleRow,
            RefusalReason::UnreadableTarget,
            RefusalReason::WriteFailed,
            RefusalReason::NotFound,
            RefusalReason::NoReadableColumn,
            RefusalReason::InTransaction,
        ]
        .into_iter()
        .map(|r| Refusal::new(r).message())
        .collect();
        assert!(messages.iter().all(|m| m == &messages[0]), "{messages:?}");
        assert_ne!(
            messages[0],
            runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED,
            "key resolved"
        );
        assert!(!messages[0].is_empty());
        assert_eq!(
            messages[0],
            t(runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED)
        );
    }

    #[test]
    fn a_delete_blocked_by_related_rows_names_none_of_them() {
        let refusal = Refusal::new(RefusalReason::LinkedRecords);
        let message = refusal.message();
        assert_eq!(
            message,
            t(runique_i18n::keys::framework::forms::error::DELETE_LINKED)
        );
        assert_ne!(
            message,
            t(runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED)
        );
        let lower = message.to_ascii_lowercase();
        assert!(!lower.contains("foreign key"));
        assert!(!lower.contains("constraint"));
    }
}
