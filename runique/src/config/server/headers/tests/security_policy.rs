use super::SecurityPolicy;

#[test]
fn a_source_browsers_misread_is_named_with_its_directive() {
    let policy = SecurityPolicy {
        script_src: vec!["self".into(), "nonce-abc".into(), "'self'".into()],
        img_src: vec!["https://a.example; script-src *".into(), "data:".into()],
        font_src: vec!["https://é.example".into()],
        ..SecurityPolicy::default()
    };
    assert_eq!(
        policy.unusable_sources(),
        [
            ("script-src", "self"),
            ("script-src", "nonce-abc"),
            ("img-src", "https://a.example; script-src *"),
            ("font-src", "https://é.example"),
        ]
    );
}

#[test]
fn the_presets_and_usual_sources_are_all_readable() {
    let mut usual = SecurityPolicy::default();
    usual.merge_htmx_hashes();
    usual.connect_src = [
        "'self'",
        "wss://live.example.com",
        "*.example.com",
        "http://localhost:3000",
    ]
    .map(String::from)
    .to_vec();
    for policy in [
        usual,
        SecurityPolicy::strict(),
        SecurityPolicy::permissive(),
    ] {
        assert!(policy.unusable_sources().is_empty(), "{policy:?}");
    }
}
