//! When a certificate is renewed, and where it is stored once obtained.
use std::{error::Error, future::Future, path::Path};

use chrono::Utc;

use crate::atomic::private_file::write;

/// Whether the certificate at `cert_path` must be replaced: missing,
/// unreadable, not issued for `domain`, or with less than a third of its
/// lifetime left (Let's Encrypt's advice, whatever the lifetime).
pub(super) async fn cert_needs_renewal(cert_path: &Path, domain: &str) -> bool {
    let Ok(bytes) = tokio::fs::read(cert_path).await else {
        tracing::info!(
            "{}",
            crate::translation::tf(
                runique_i18n::keys::framework::server::log::CERTIFICATE_MISSING_UNREADABLE,
                &[domain]
            )
        );
        return true;
    };
    let Ok((_, perm)) = x509_parser::pem::parse_x509_pem(&bytes) else {
        tracing::info!(
            "{}",
            crate::translation::tf(
                runique_i18n::keys::framework::server::log::CERTIFICATE_NOT_VALID_PEM,
                &[domain]
            )
        );
        return true;
    };
    let Ok(cert) = perm.parse_x509() else {
        tracing::info!(
            "{}",
            crate::translation::tf(
                runique_i18n::keys::framework::server::log::CERTIFICATE_NOT_VALID_X_509_CERTIFICATE,
                &[domain]
            )
        );
        return true;
    };
    let covers_domain = cert
        .subject_alternative_name()
        .ok()
        .flatten()
        .is_some_and(|san| {
            san.value.general_names.iter().any(|name| {
                matches!(name, x509_parser::extensions::GeneralName::DNSName(d)
                    if d.eq_ignore_ascii_case(domain))
            })
        });
    if !covers_domain {
        tracing::info!(
            "{}",
            crate::translation::tf(
                runique_i18n::keys::framework::server::log::CERTIFICATE_DOES_NOT_COVER_DOMAIN,
                &[domain]
            )
        );
        return true;
    }
    let validity = cert.validity();
    let not_before = validity.not_before.timestamp();
    let not_after = validity.not_after.timestamp();
    let re_new_from = not_after - (not_after - not_before) / 3;
    Utc::now().timestamp() >= re_new_from
}

/// Runs `renew` when the certificate at `cert_path` must be replaced (see
/// [`cert_needs_renewal`]). Returns whether it ran.
pub(super) async fn renew_if_due<F, Fut>(cert_path: &Path, domain: &str, renew: F) -> bool
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
{
    if !cert_needs_renewal(cert_path, domain).await {
        return false;
    }
    renew().await;
    true
}

/// Obtains a certificate from Let's Encrypt and stores it in `certs_dir`.
/// Its own dates decide when it is renewed ([`cert_needs_renewal`]).
pub(super) async fn obtain_and_store(
    domain: &str,
    email: &str,
    challenge_store: super::ChallengeStore,
    certs_dir: &str,
) -> Result<(Vec<u8>, Vec<u8>), Box<dyn Error>> {
    let (cert, key) = super::obtain_certificate(
        domain,
        email,
        challenge_store,
        false, // production — use true for testing
    )
    .await?;
    tokio::fs::create_dir_all(certs_dir).await?;
    tokio::fs::write(format!("{certs_dir}/cert.pem"), &cert).await?;
    write(Path::new(&format!("{certs_dir}/key.pem")), &key)?;
    tracing::info!(
        domain,
        "{}",
        crate::translation::t(
            runique_i18n::keys::framework::server::log::CERTIFICATE_OBTAINED_STORED
        )
    );
    Ok((cert, key))
}

#[cfg(test)]
#[path = "tests/renewal.rs"]
mod tests;
