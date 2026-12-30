use super::*;

#[test]
fn a_range_is_read_from_its_text() {
    let range: Cidr = " 10.0.0.0 / 8 ".parse().unwrap();
    assert_eq!(
        <(IpAddr, u8)>::from(range),
        ("10.0.0.0".parse().unwrap(), 8)
    );
    for refused in [
        "10.0.0.0",
        "10.0.0.0/33",
        "::1/129",
        "10.0.0.0/-1",
        "host/8",
        "/8",
        "",
    ] {
        assert_eq!(refused.parse::<Cidr>(), Err(InvalidCidr), "{refused}");
    }
}

/// Stored as the address and its prefix; a prefix too long is refused there too.
#[test]
fn a_range_is_stored_as_a_pair() {
    let range: Cidr = "fc00::/7".parse().unwrap();
    let stored = serde_json::to_string(&range).unwrap();
    assert_eq!(stored, r#"["fc00::",7]"#);
    assert_eq!(serde_json::from_str::<Cidr>(&stored).unwrap(), range);
    assert!(serde_json::from_str::<Cidr>(r#"["10.0.0.0",33]"#).is_err());
}
