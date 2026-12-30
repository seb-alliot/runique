//! Built and ready-to-launch Runique application.
use std::{error::Error, io, net::SocketAddr};

use axum::Router;
use tokio::{net::TcpListener, signal};

use super::builder::RuniqueAppBuilder;
use crate::{
    aliases::AEngine,
    config::RuniqueConfig,
    translation::{t, tf},
};

// ═══════════════════════════════════════════════════════════════
// RuniqueApp — Built application, ready to be launched
// ═══════════════════════════════════════════════════════════════

/// Compiled application: engine + router ready to serve HTTP requests.
pub struct RuniqueApp {
    /// Shared engine containing config, Tera, DB, and security policies.
    pub engine: AEngine,
    /// Axum router with all attached middlewares.
    pub router: Router,
    /// Keeps the non-blocking log file writers alive for the app's lifetime.
    /// Dropping these flushes and stops the background writer threads.
    pub _log_guards: Vec<tracing_appender::non_blocking::WorkerGuard>,
    /// The `with_subprocess` processes, stopped once the server is done.
    #[cfg(feature = "subprocess")]
    pub(crate) upstreams: Vec<crate::subprocess::Upstream>,
}

/// The startup line naming the database: its engine and, when the environment
/// tells it, its name. A connection built another way shows the engine alone
/// rather than a name that may not be its own.
#[cfg(feature = "orm")]
fn connected_db_message(backend: sea_orm::DbBackend) -> String {
    let engine = format!("{backend:?}");
    match crate::db::DatabaseConfig::displayed_name() {
        Some(name) => tf(
            runique_i18n::keys::framework::server::info::CONNECTED_DB,
            &[engine, name],
        ),
        None => tf(
            runique_i18n::keys::framework::server::info::CONNECTED_ENGINE,
            &[engine],
        ),
    }
}

/// Resolves when the server is asked to stop: Ctrl+C, or SIGTERM on Unix
/// (what `systemctl stop` and `docker stop` send). Without the second, those
/// cut the requests in flight (and a container, deaf to SIGTERM as PID 1,
/// is killed after its grace period).
pub(crate) async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = signal::ctrl_c().await {
            crate::log::builder::ctrl_c_not_installed(&error);
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(error) => {
                crate::log::builder::sigterm_not_installed(&error);
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
    println!(
        "\n{}",
        t(runique_i18n::keys::framework::server::info::SHUTTING_DOWN)
    );
}

impl RuniqueApp {
    /// Creates a new builder to configure the application.
    ///
    /// Shortcut to [`RuniqueAppBuilder::new`].
    pub fn builder(config: RuniqueConfig) -> RuniqueAppBuilder {
        RuniqueAppBuilder::new(config)
    }

    /// Launches the server.
    /// - If `ACME_ENABLED=true`: provisions TLS via Let's Encrypt and serves HTTPS on port 443.
    /// - Otherwise: serves HTTP on the configured port.
    pub async fn run(self) -> Result<(), Box<dyn Error>> {
        #[cfg(not(feature = "acme"))]
        if crate::config::env::env_flag("ACME_ENABLED", false) {
            eprintln!(
                "⚠  {}",
                t(runique_i18n::keys::framework::server::error::ACME_NOT_COMPILED)
            );
            eprintln!(
                "   {}",
                t(runique_i18n::keys::framework::server::info::ACME_ADD_FEATURE)
            );
        }

        #[cfg(feature = "acme")]
        if self.engine.config.server.tls.certificate.automatic {
            return crate::acme::run_with_acme(self).await;
        }

        self.run_http().await
    }

    /// What the terminal shows once the server is about to listen on `url`.
    pub(crate) fn print_startup_banner(&self, url: &str) {
        println!(
            "   {}",
            t(runique_i18n::keys::framework::server::info::OPERATIONAL)
        );
        println!(
            "      └──>  {}",
            tf(
                runique_i18n::keys::framework::server::info::LAUNCHED,
                &[url]
            )
        );

        #[cfg(feature = "orm")]
        {
            println!(
                "          └──>  {}",
                connected_db_message(self.engine.db.get_database_backend())
            );
            #[cfg(feature = "test-utils")]
            eprintln!(
                "          └──>  {}",
                t(runique_i18n::keys::framework::server::info::TEST_UTILS_FEATURE_ENABLED)
            );
        }
        println!(
            "              └──> {}",
            t(runique_i18n::keys::framework::server::hint::STOP)
        );
    }

    /// Standard HTTP server (no TLS).
    async fn run_http(self) -> Result<(), Box<dyn Error>> {
        let addr = self.engine.config.server.listen.address();

        // The port first: the terminal never announces a server that can't open it.
        let listener = TcpListener::bind(&addr).await.map_err(|e| {
            io::Error::new(
                e.kind(),
                tf(
                    runique_i18n::keys::framework::server::error::CANNOT_LISTEN,
                    &[addr.clone(), e.to_string()],
                ),
            )
        })?;
        self.print_startup_banner(&format!("http://{addr}"));
        self.serve_until(listener, shutdown_signal()).await
    }

    /// Serves until `stop` resolves, lets the requests in flight finish, then
    /// stops the `with_subprocess` processes, in that order, so a request
    /// forwarded to one of them still gets its answer.
    pub(crate) async fn serve_until(
        self,
        listener: TcpListener,
        stop: impl std::future::Future<Output = ()> + Send + 'static,
    ) -> Result<(), Box<dyn Error>> {
        axum::serve(
            listener,
            self.router
                .into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(stop)
        .await?;
        #[cfg(feature = "subprocess")]
        crate::subprocess::shutdown_all(&self.upstreams).await;
        Ok(())
    }
}

#[cfg(all(test, feature = "orm"))]
#[path = "tests/connected_db_tests.rs"]
mod connected_db_tests;

#[cfg(all(test, unix))]
#[path = "tests/shutdown_tests.rs"]
mod shutdown_tests;
