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
