use super::LoginError;

#[test]
fn a_refused_sign_in_says_why_and_a_store_failure_names_its_cause() {
    let cannot = LoginError::CannotSignIn.to_string();
    let store = LoginError::Session(tower_sessions::session::Error::Store(
        tower_sessions::session_store::Error::Backend("store down".into()),
    ))
    .to_string();
    assert!(!cannot.is_empty());
    assert_ne!(cannot, store);
    assert!(store.contains("store down"), "{store}");
}
