use super::*;

/// The page never shows the database's words, even a `Custom` that reads
/// like a sentence: they go to the log.
#[test]
fn a_database_failure_is_logged_and_shown_as_the_general_sentence() {
    let mut logged = None;
    let shown = GateError::from(DbErr::Custom("secret table is missing".into()))
        .sentence(|error| logged = Some(error.to_string()));
    assert_eq!(shown, Refusal::new(RefusalReason::NoRight).message());
    assert!(logged.is_some_and(|line| line.contains("secret table is missing")));
}

#[test]
fn a_refusal_keeps_its_sentence_and_logs_nothing_as_a_failure() {
    let shown = GateError::from(RefusalReason::LinkedRecords)
        .sentence(|error| panic!("logged as a failure: {error}"));
    assert_eq!(shown, Refusal::new(RefusalReason::LinkedRecords).message());
}
