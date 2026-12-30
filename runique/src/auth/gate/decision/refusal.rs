//! One answer for every refusal. "Doesn't exist", "out of the parent", "no
//! right", "protected account" look the same from outside, so ids can't be
//! enumerated; the reason only goes to the logs.
//!
//! A few refusals have a sentence of their own ([`Sentence`]): each tells its
//! reader something they already see, or that the page must say.
use crate::translation::t;

#[derive(Debug)]
pub struct Refusal {
    /// Logged when the refusal is made; kept on the value for the tests only.
    #[cfg(test)]
    reason: RefusalReason,
    /// Production keeps the sentence rather than the reason, so that every
    /// other refusal stays indistinguishable.
    sentence: Sentence,
}

/// What a refusal says to the account that receives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sentence {
    /// The one answer of every other reason.
    NotAllowed,
    /// Names neither the rows that still point here nor how many; the
    /// caller's rights do not change it.
    LinkedRecords,
    /// The actor manages the account and sees its groups.
    StillManager,
    /// The selector offers valid receivers alone: this answers a forged form
    /// or a race, whatever the cause.
    #[cfg(feature = "admin")]
    UnsuitableReceiver,
    /// A director reads who belongs to the group.
    #[cfg(feature = "admin")]
    RankedMembers,
}

/// Never shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefusalReason {
    NoRight,
    NotOwner,
    /// The user's rank manages no account.
    RankTooLow,
    /// A rank flag on `write::insert` or `write::update`. A rank change goes
    /// through `set_rank`, which keeps the ceiling, the last director, the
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
    /// The account still answers for groups the actor can't take back.
    StillManager,
    /// A group handed to an account that can't receive it.
    #[cfg(feature = "admin")]
    UnsuitableReceiver,
    /// A group with ranked members handed to an admin.
    #[cfg(feature = "admin")]
    RankedMembers,
}

impl RefusalReason {
    const fn sentence(self) -> Sentence {
        match self {
            Self::LinkedRecords => Sentence::LinkedRecords,
            Self::StillManager => Sentence::StillManager,
            #[cfg(feature = "admin")]
            Self::UnsuitableReceiver => Sentence::UnsuitableReceiver,
            #[cfg(feature = "admin")]
            Self::RankedMembers => Sentence::RankedMembers,
            Self::NoRight
            | Self::NotOwner
            | Self::RankTooLow
            | Self::RankNotWritable
            | Self::LookupFailed
            | Self::StaleRow
            | Self::UnreadableTarget
            | Self::WriteFailed
            | Self::NotFound
            | Self::NoReadableColumn
            | Self::InTransaction => Sentence::NotAllowed,
        }
    }
}

impl Refusal {
    #[track_caller]
    pub(crate) fn new(reason: RefusalReason) -> Self {
        crate::log::auth::admin_action_refused(reason);
        Self::already_logged(reason)
    }

    /// A refusal whose cause the caller has just logged on a line of its own.
    pub(crate) const fn already_logged(reason: RefusalReason) -> Self {
        Self {
            #[cfg(test)]
            reason,
            sentence: reason.sentence(),
        }
    }

    #[cfg(test)]
    pub(crate) fn reason(&self) -> &RefusalReason {
        &self.reason
    }

    /// The message shown.
    pub fn message(&self) -> String {
        use runique_i18n::keys::{admin, framework};
        t(match self.sentence {
            Sentence::NotAllowed => admin::access::error::ACTION_NOT_ALLOWED,
            Sentence::LinkedRecords => framework::forms::error::DELETE_LINKED,
            Sentence::StillManager => admin::access::error::STILL_MANAGER,
            #[cfg(feature = "admin")]
            Sentence::UnsuitableReceiver => admin::transfer::error::UNSUITABLE,
            #[cfg(feature = "admin")]
            Sentence::RankedMembers => admin::transfer::error::RANKED_MEMBERS,
        })
        .into_owned()
    }
}

#[cfg(test)]
#[path = "tests/refusal.rs"]
mod tests;
