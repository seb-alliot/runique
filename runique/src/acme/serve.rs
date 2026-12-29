//! The server Runique runs when it holds the certificate itself: port 80 for
//! the ACME challenge and the redirect, port 443 for the application.
use std::{
    collections::HashMap,
    error::Error,
    net::SocketAddr,
    path::{Path as FsPath, PathBuf},
    sync::Arc,
    time::Duration,
};

use axum::{
    Router,
    extract::{Path, State},
    http::Uri,
    response::Redirect,
    routing::get,
};
use axum_server::tls_rustls::RustlsConfig;
use runique_i18n::keys::framework::build::error;
use tokio::{net::TcpListener, sync::RwLock};

use super::{
    ChallengeStore,
    renewal::{cert_needs_renewal, obtain_and_store, renew_if_due},
};
use crate::{
    app::runique_app::{RuniqueApp, shutdown_signal},
    translation::t,
};

/// The certificate and its private key, in PEM.
type PemPair = (Vec<u8>, Vec<u8>);

/// HTTPS server with automatic Let's Encrypt certificate (ACME HTTP-01).
///
/// Flow:
/// 1. Start HTTP server on port 80 (ACME challenge + redirect to HTTPS)
/// 2. Obtain certificate from Let's Encrypt (or load existing from ./certs/)
/// 3. Start HTTPS server on port 443
pub(crate) async fn run_with_acme(app: RuniqueApp) -> Result<(), Box<dyn Error>> {
    // Err = a crypto provider is already installed (rustls idiom) → harmless, not a
    // swallowed error: the goal (a default provider is in place) is met.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    let certificate = ManagedCertificate::from_app(&app)?;
    let ip = app.engine.config.server.listen.ip_address.clone();

    serve_port_80(&ip, &certificate).await?;
    let (cert, key) = certificate.load_or_obtain().await?;
    let tls_config = RustlsConfig::from_pem(cert, key).await?;
    let domain = certificate.domain.clone();
    tokio::spawn(certificate.keep_current(tls_config.clone()));

    app.print_startup_banner(&format!("https://{domain}"));

    // ConnectInfo must be propagated so `trusted_proxies` sees the real peer IP.
    // Without it, conn_ip defaults to loopback (trusted) and X-Forwarded-For
    // becomes spoofable in standalone-TLS mode (no reverse proxy).
    // Requests in flight get this long to finish once the stop is asked.
    let handle = axum_server::Handle::<SocketAddr>::new();
    let stop = handle.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        stop.graceful_shutdown(Some(Duration::from_secs(30)));
    });
    axum_server::bind_rustls(format!("{ip}:443").parse::<SocketAddr>()?, tls_config)
        .handle(handle)
        .serve(
            app.router
                .into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await?;
    // After the requests in flight: a forwarded one still gets its answer.
    #[cfg(feature = "subprocess")]
    crate::subprocess::shutdown_all(&app.upstreams).await;

    Ok(())
}

/// Starts the HTTP server of port 80: the ACME challenges, and a redirect to
/// HTTPS for everything else.
async fn serve_port_80(ip: &str, certificate: &ManagedCertificate) -> Result<(), Box<dyn Error>> {
    let domain = certificate.domain.clone();
    let router = Router::new()
        .route(
            "/.well-known/acme-challenge/{token}",
            get(
                |Path(token): Path<String>, State(store): State<ChallengeStore>| async move {
                    let map = store.read().await;
                    match map.get(&token) {
                        Some(key_auth) => key_auth.clone(),
                        None => String::from("not found"),
                    }
                },
            ),
        )
        // Same path and query in HTTPS; the host comes from the config,
        // never from the request's `Host` header.
        .fallback(move |uri: Uri| {
            let domain = domain.clone();
            async move {
                let path = uri.path_and_query().map_or("/", |pq| pq.as_str());
                Redirect::permanent(&format!("https://{domain}{path}"))
            }
        })
        .with_state(certificate.challenges.clone());

    let listener = TcpListener::bind(format!("{ip}:80")).await?;
    tokio::spawn(async move {
        // Never silent: without it the ACME challenge can't be answered, and
        // the next renewal fails weeks later with nothing to explain it.

        axum::serve(listener, router)
            .await
            .inspect_err(|error| crate::log::middleware::http_server_stopped(error))
            .ok();
    });
    Ok(())
}

/// The certificate of the application's domain: who asks for it, and the
/// folder holding it.
struct ManagedCertificate {
    domain: String,
    email: String,
    folder: String,
    /// The answers to the ACME HTTP-01 challenges, shared with port 80.
    challenges: ChallengeStore,
}

impl ManagedCertificate {
    fn from_app(app: &RuniqueApp) -> Result<Self, String> {
        let config = &app.engine.config.server.tls.certificate;
        let missing = |key: &'static str| move || t(key).into_owned();
        Ok(Self {
            domain: config
                .domain
                .clone()
                .ok_or_else(missing(error::ACME_DOMAIN_MISSING))?,
            email: config
                .contact_email
                .clone()
                .ok_or_else(missing(error::ACME_EMAIL_MISSING))?,
            folder: config.folder.clone(),
            challenges: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    fn cert_path(&self) -> PathBuf {
        PathBuf::from(format!("{}/cert.pem", self.folder))
    }

    fn key_path(&self) -> PathBuf {
        PathBuf::from(format!("{}/key.pem", self.folder))
    }

    /// The certificate on disk, or a new one when it is missing or due. A
    /// refusal from ACME falls back to the one on disk.
    async fn load_or_obtain(&self) -> Result<PemPair, Box<dyn Error>> {
        let (cert_path, key_path) = (self.cert_path(), self.key_path());

        if key_path.exists() && !cert_needs_renewal(&cert_path, &self.domain).await {
            crate::log::middleware::existing_certificate_loaded(&self.folder);
            return read_pems(&cert_path, &key_path).await;
        }
        match obtain_and_store(
            &self.domain,
            &self.email,
            self.challenges.clone(),
            &self.folder,
        )
        .await
        {
            // ACME failed (rate-limit, network issue, etc.)
            // Fall back to the existing cert on disk if available
            Err(e) if cert_path.exists() && key_path.exists() => {
                crate::log::middleware::first_renewal_failed(&e);
                read_pems(&cert_path, &key_path).await
            }
            obtained => obtained,
        }
    }

    /// Checks the certificate again every 12 hours: a process running past its
    /// renewal date gets the new one without a restart.
    async fn keep_current(self, tls: RustlsConfig) {
        let cert_path = self.cert_path();
        let mut ticker = tokio::time::interval(Duration::from_secs(12 * 3600));
        ticker.tick().await;
        loop {
            ticker.tick().await;
            renew_if_due(&cert_path, &self.domain, || self.renew(&tls)).await;
        }
    }

    /// Obtains a new certificate and hands it to the running server.
    async fn renew(&self, tls: &RustlsConfig) {
        let obtained = obtain_and_store(
            &self.domain,
            &self.email,
            self.challenges.clone(),
            &self.folder,
        )
        .await
        .map_err(|e| e.to_string());
        let (cert, key) = match obtained {
            Ok(pems) => pems,
            Err(e) => {
                crate::log::middleware::renewal_failed(&e);
                return;
            }
        };
        match tls.reload_from_pem(cert, key).await {
            Ok(()) => crate::log::middleware::certificate_renewed(),
            Err(e) => crate::log::middleware::renewed_certificate_not_loaded(&e),
        }
    }
}

async fn read_pems(cert_path: &FsPath, key_path: &FsPath) -> Result<PemPair, Box<dyn Error>> {
    Ok((
        tokio::fs::read(cert_path).await?,
        tokio::fs::read(key_path).await?,
    ))
}
