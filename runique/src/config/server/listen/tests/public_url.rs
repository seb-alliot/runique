use super::public_link_base;

#[test]
fn the_configured_base_loses_its_trailing_slash() {
    assert_eq!(
        public_link_base(Some("https://mysite.com/")).as_deref(),
        Some("https://mysite.com")
    );
}

#[test]
fn no_configured_base_means_no_link() {
    assert_eq!(public_link_base(None), None);
}
