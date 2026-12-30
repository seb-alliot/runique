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

/// A refusal with a sentence of its own tells what the page must say, and
/// the cause stays readable by the tests alone.
#[cfg(feature = "admin")]
#[test]
fn a_refusal_the_page_must_explain_has_its_own_sentence() {
    use runique_i18n::keys::admin::{access, transfer};
    let expected = [
        (RefusalReason::StillManager, access::error::STILL_MANAGER),
        (
            RefusalReason::UnsuitableReceiver,
            transfer::error::UNSUITABLE,
        ),
        (
            RefusalReason::RankedMembers,
            transfer::error::RANKED_MEMBERS,
        ),
    ];
    for (reason, key) in expected {
        let refusal = Refusal::already_logged(reason);
        assert_eq!(refusal.message(), t(key), "{reason:?}");
        assert_ne!(refusal.message(), key, "key resolved");
        assert_eq!(refusal.reason(), &reason);
    }
}
