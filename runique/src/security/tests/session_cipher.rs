use super::SessionKey;

#[test]
fn debug_never_shows_the_key() {
    let key = SessionKey([0xAB; 32]);
    let shown = format!("{key:?}");
    assert_eq!(shown, "SessionKey(..)");
    let raw = format!("{:?}", key.0);
    assert!(!shown.contains(&raw));
}
