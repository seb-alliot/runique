use super::*;

fn nonce_attr() -> String {
    let nonce = CspNonce::generate();
    format!("nonce=\"{}\"", nonce.as_str())
}

#[test]
fn test_nonce_generation() {
    let nonce1 = CspNonce::generate();
    let nonce2 = CspNonce::generate();

    assert!(!nonce1.as_str().is_empty());
    assert!(!nonce2.as_str().is_empty());
    assert_ne!(nonce1.as_str(), nonce2.as_str());
}

#[test]
fn test_nonce_attr() {
    let attr = nonce_attr();
    assert!(attr.starts_with("nonce="));
    assert!(attr.contains('"'));
}
