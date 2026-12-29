use super::*;

/// C5: only GET/HEAD are exempt; every other method (including
/// OPTIONS/TRACE) requires a token (fail-closed). Single source of the policy.
#[test]
fn csrf_required_only_exempts_safe_methods() {
    assert!(!csrf_required(&Method::GET), "GET exempté");
    assert!(!csrf_required(&Method::HEAD), "HEAD exempté");
    for m in [
        Method::POST,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
        Method::OPTIONS,
        Method::TRACE,
    ] {
        assert!(csrf_required(&m), "{m} doit exiger un token CSRF");
    }
}

#[test]
fn is_csrf_exempt_matches_exact_path_only() {
    let exempt = vec!["/webhooks/stripe".to_string(), "/health".to_string()];
    assert!(is_csrf_exempt("/webhooks/stripe", &exempt));
    assert!(is_csrf_exempt("/health", &exempt));
    assert!(
        !is_csrf_exempt("/webhooks/stripe/extra", &exempt),
        "pas de match par préfixe"
    );
    assert!(!is_csrf_exempt("/other", &exempt));
    assert!(!is_csrf_exempt("/webhooks/stripe", &[]), "liste vide");
}
