//! Built and ready-to-launch Runique application.
use std::{error::Error, net::SocketAddr};

use axum::Router;
use tokio::{net::TcpListener, signal};

use super::builder::RuniqueAppBuilder;
use crate::{
    config::RuniqueConfig,
    translation::{t, tf},
    utils::aliases::AEngine,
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
    /// The `with_typescript` processes, stopped once the server is done.
    #[cfg(feature = "subprocess")]
    pub(crate) upstreams: Vec<crate::subprocess::Upstream>,
}

/// The startup line naming the database: its engine and, when the environment
/// tells it, its name. A connection built another way shows the engine alone
/// rather than a name that may not be its own.
#[cfg(feature = "orm")]
pub(crate) fn connected_db_message(backend: sea_orm::DbBackend) -> String {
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
            tracing::warn!(%error, "{}", crate::translation::t(runique_i18n::keys::framework::server::log::CTRL_C_NOT_INSTALLED));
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
                tracing::warn!(%error, "{}", crate::translation::t(runique_i18n::keys::framework::server::log::SIGTERM_NOT_INSTALLED));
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
        if self.engine.config.security.acme_enabled {
            return self.run_with_acme().await;
        }

        self.run_http().await
    }

    /// Standard HTTP server (no TLS).
    async fn run_http(self) -> Result<(), Box<dyn Error>> {
        let addr = format!(
            "{}:{}",
            self.engine.config.server.ip_server, self.engine.config.server.port
        );

        println!(
            "   {}",
            t(runique_i18n::keys::framework::server::info::OPERATIONAL)
        );
        println!(
            "      └──>  {}",
            tf(
                runique_i18n::keys::framework::server::info::LAUNCHED,
                &[format!("http://{addr}")]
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
            println!(
                "              └──> {}",
                t(runique_i18n::keys::framework::server::hint::STOP)
            );
        }

        let listener = TcpListener::bind(&addr).await?;
        self.serve_until(listener, shutdown_signal()).await
    }

    /// Serves until `stop` resolves, lets the requests in flight finish, then
    /// stops the `with_typescript` processes, in that order, so a request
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
mod connected_db_tests {
    use sea_orm::DbBackend;

    use super::connected_db_message;
    use crate::{
        db::DatabaseConfig,
        translation::{keys::framework::server::info, tf},
    };

    /// The engine's name always leads, and the line follows what the
    /// environment tells of the database: the two lines are not the same text.
    #[test]
    fn the_line_names_the_engine_and_the_database_the_environment_gives() {
        for (backend, name) in [
            (DbBackend::Sqlite, "Sqlite"),
            (DbBackend::Postgres, "Postgres"),
            (DbBackend::MySql, "MySql"),
        ] {
            let message = connected_db_message(backend);
            let expected = match DatabaseConfig::displayed_name() {
                Some(database) => tf(info::CONNECTED_DB, &[name.to_string(), database]),
                None => tf(info::CONNECTED_ENGINE, &[name.to_string()]),
            };
            assert_eq!(message, expected);
            assert!(message.contains(name), "{message}");
        }
        assert_ne!(
            connected_db_message(DbBackend::Sqlite),
            connected_db_message(DbBackend::Postgres)
        );
    }
}

#[cfg(all(test, unix))]
mod shutdown_tests {
    use std::time::Duration;

    use serial_test::serial;
    use tokio::time::timeout;

    use super::shutdown_signal;

    /// Whether `shutdown_signal` resolves after `signal` is sent to this
    /// process. Without a signal it must still be waiting: the first poll also
    /// installs the handlers, so that the signal below never reaches the
    /// default action, which would end the test process.
    async fn resolves_after(signal: libc::c_int) -> (bool, bool) {
        let mut stop = Box::pin(shutdown_signal());
        let waits_without_signal = timeout(Duration::from_millis(200), &mut stop)
            .await
            .is_err();
        // SAFETY: `kill` on our own pid with a plain signal number.
        let sent = unsafe { libc::kill(libc::getpid(), signal) };
        assert_eq!(sent, 0, "kill failed");
        let resolved = timeout(Duration::from_secs(5), &mut stop).await.is_ok();
        (waits_without_signal, resolved)
    }

    // Serial: a signal goes to the whole process, so any other waiting
    // `shutdown_signal` would resolve with it.
    #[tokio::test]
    #[serial]
    async fn it_waits_for_a_signal_then_stops_on_sigterm() {
        assert_eq!(resolves_after(libc::SIGTERM).await, (true, true));
    }

    #[tokio::test]
    #[serial]
    async fn it_waits_for_a_signal_then_stops_on_ctrl_c() {
        assert_eq!(resolves_after(libc::SIGINT).await, (true, true));
    }
}
