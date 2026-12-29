use super::*;

#[test]
fn the_prepared_header_is_the_one_the_policy_writes() {
    let without_nonce_places = SecurityPolicy {
        script_src: Vec::new(),
        style_src: Vec::new(),
        ..SecurityPolicy::default()
    };
    for policy in [
        SecurityPolicy::default(),
        SecurityPolicy::strict(),
        SecurityPolicy::permissive(),
        without_nonce_places,
    ] {
        let header = CspHeader::default();
        for nonce in ["first", "second"] {
            assert_eq!(
                header.with_nonce(&policy, nonce),
                policy.to_header_value(Some(nonce))
            );
        }
    }
}
