use std::sync::atomic::{AtomicUsize, Ordering};

use super::{cert_needs_renewal, renew_if_due};

const DAY: time::Duration = time::Duration::days(1);

/// A self-signed certificate for `domain`, valid from `before` ago to
/// `after` from now, written to `path`.
fn write_cert(path: &std::path::Path, domain: &str, before: time::Duration, after: time::Duration) {
    let mut params = rcgen::CertificateParams::new(vec![domain.to_string()]).unwrap();
    let now = time::OffsetDateTime::now_utc();
    params.not_before = now - before;
    params.not_after = now + after;
    let key = rcgen::KeyPair::generate().unwrap();
    std::fs::write(path, params.self_signed(&key).unwrap().pem()).unwrap();
}

fn temp_cert() -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = crate::test_support::test_dir("rq_acme");
    let path = dir.join("cert.pem");
    (dir, path)
}

#[tokio::test]
async fn a_certificate_missing_unreadable_or_for_another_domain_is_renewed() {
    let (dir, path) = temp_cert();
    assert!(cert_needs_renewal(&path, "example.test").await, "missing");
    std::fs::write(&path, "not a certificate").unwrap();
    assert!(
        cert_needs_renewal(&path, "example.test").await,
        "unreadable"
    );
    write_cert(&path, "other.test", 10 * DAY, 80 * DAY);
    assert!(
        cert_needs_renewal(&path, "example.test").await,
        "another domain"
    );
    write_cert(&path, "example.test", 10 * DAY, 80 * DAY);
    assert!(
        !cert_needs_renewal(&path, "example.test").await,
        "its domain"
    );
    assert!(
        !cert_needs_renewal(&path, "EXAMPLE.test").await,
        "DNS names ignore case"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_certificate_is_renewed_once_a_third_of_its_life_is_left() {
    let (dir, path) = temp_cert();
    // 90 days: renewed from 30 days left.
    write_cert(
        &path,
        "example.test",
        60 * DAY,
        30 * DAY + time::Duration::minutes(2),
    );
    assert!(
        !cert_needs_renewal(&path, "example.test").await,
        "just over a third left"
    );
    write_cert(&path, "example.test", 60 * DAY, 30 * DAY);
    assert!(
        cert_needs_renewal(&path, "example.test").await,
        "a third left"
    );
    // 45 days: the rule follows the lifetime, renewed from 15 days left.
    write_cert(&path, "example.test", 20 * DAY, 25 * DAY);
    assert!(
        !cert_needs_renewal(&path, "example.test").await,
        "45 days, 25 left"
    );
    write_cert(&path, "example.test", 35 * DAY, 10 * DAY);
    assert!(
        cert_needs_renewal(&path, "example.test").await,
        "45 days, 10 left"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_renewal_runs_once_due_and_never_before() {
    let (dir, path) = temp_cert();
    let runs = AtomicUsize::new(0);
    let renew = || async {
        runs.fetch_add(1, Ordering::SeqCst);
    };

    write_cert(&path, "example.test", 10 * DAY, 80 * DAY);
    assert!(!renew_if_due(&path, "example.test", renew).await);
    assert_eq!(runs.load(Ordering::SeqCst), 0, "not due yet");

    write_cert(&path, "example.test", 80 * DAY, 10 * DAY);
    assert!(renew_if_due(&path, "example.test", renew).await);
    assert_eq!(runs.load(Ordering::SeqCst), 1, "due: renewed once");
    let _ = std::fs::remove_dir_all(&dir);
}
