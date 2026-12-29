use super::*;

#[test]
fn test_exact_match() {
    let validator = HostPolicy::new(vec!["exemple.com".to_string()], true);

    assert!(validator.is_host_allowed("exemple.com"));
    assert!(!validator.is_host_allowed("www.exemple.com"));
    assert!(!validator.is_host_allowed("malicious.com"));
}

#[test]
fn test_wildcard_subdomain() {
    let validator = HostPolicy::new(vec![".exemple.com".to_string()], true);
    assert!(validator.is_host_allowed("exemple.com"));
    assert!(validator.is_host_allowed("www.exemple.com"));
    assert!(validator.is_host_allowed("api.exemple.com"));
    assert!(validator.is_host_allowed("admin.api.exemple.com"));
    assert!(!validator.is_host_allowed("malicious.com"));
}

#[test]
fn a_host_matches_whatever_its_case_or_trailing_dot() {
    let validator = HostPolicy::new(
        vec!["Exemple.com".to_string(), ".Api.exemple.com".to_string()],
        true,
    );
    for host in [
        "exemple.com",
        "EXEMPLE.COM",
        "exemple.com.",
        "Exemple.Com:8080",
    ] {
        assert!(validator.is_host_allowed(host), "{host}");
    }
    assert!(validator.is_host_allowed("V1.API.exemple.com."));
    for host in [
        "exemple.com..",
        "xexemple.com",
        "exemple.co",
        "evil-api.exemple.com",
    ] {
        assert!(!validator.is_host_allowed(host), "{host}");
    }
}

#[test]
fn an_empty_host_matches_no_entry_even_an_empty_one() {
    let validator = HostPolicy::new(vec![String::new(), "exemple.com".to_string()], true);
    for host in ["", ".", ":8080"] {
        assert!(!validator.is_host_allowed(host), "{host:?}");
    }
    assert!(validator.is_host_allowed("exemple.com"));
}

#[test]
fn test_wildcard_all() {
    let validator = HostPolicy::new(vec!["*".to_string()], true);

    assert!(validator.is_host_allowed("exemple.com"));
    assert!(validator.is_host_allowed("anything.com"));
}

#[test]
fn test_multiple_hosts() {
    let validator = HostPolicy::new(
        vec![
            "exemple.com".to_string(),
            "www.exemple.com".to_string(),
            ".api.exemple.com".to_string(),
        ],
        true,
    );

    assert!(validator.is_host_allowed("exemple.com"));
    assert!(validator.is_host_allowed("www.exemple.com"));
    assert!(validator.is_host_allowed("api.exemple.com"));
    assert!(validator.is_host_allowed("v1.api.exemple.com"));
    assert!(!validator.is_host_allowed("other.exemple.com"));
}

#[test]
fn test_host_with_port() {
    let validator = HostPolicy::new(vec!["exemple.com".to_string()], true);

    assert!(validator.is_host_allowed("exemple.com:8080"));
    assert!(validator.is_host_allowed("exemple.com:443"));
}

#[test]
fn test_disabled_allows_all() {
    // Validation disabled via RUNIQUE_ENABLE_HOST_VALIDATION=false
    // Bypass happens at the middleware level, not in is_host_allowed
    let validator = HostPolicy::new(vec!["exemple.com".to_string()], false);
    assert!(!validator.is_host_allowed("anything.com"));
    assert!(!validator.is_host_allowed("malicious.com"));
}

#[test]
fn test_wildcard_subdomain_security() {
    // Test to ensure "malicious-exemple.com" does not match ".exemple.com"
    let validator = HostPolicy::new(vec![".exemple.com".to_string()], true);

    // Should match
    assert!(validator.is_host_allowed("exemple.com"));
    assert!(validator.is_host_allowed("www.exemple.com"));
    assert!(validator.is_host_allowed("api.exemple.com"));

    // Should NOT match (security bug)
    assert!(!validator.is_host_allowed("malicious-exemple.com"));
    assert!(!validator.is_host_allowed("evil-exemple.com"));
    assert!(!validator.is_host_allowed("exemple.com.evil.com"));
}
