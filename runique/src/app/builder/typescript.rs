//! `build()` step for `with_typescript`: each process started on a free local
//! port, waited for, and its prefix mounted on the router.
use axum::{Router, body::Body, http::Request, routing::any};

use crate::{
    app::staging::TypeScriptStaging,
    errors::build::BuildError,
    proxy::{Upstream, supervise::RestartPolicy},
    translation::tf,
};

/// A port the system says is free right now. Taken back at once: the process
/// binds it a moment later (it reads it from `RUNIQUE_PROXY_PORT`).
fn free_port() -> std::io::Result<u16> {
    Ok(std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port())
}

/// Starts every TypeScript process and mounts `prefix` and `prefix/{*path}`.
/// A process that can't start or doesn't listen in time fails the build —
/// the processes already started stop with the dropped router. The
/// upstreams come back too: `run()` stops them once the server is done.
pub(super) async fn mount(
    mut router: Router,
    stagings: Vec<TypeScriptStaging>,
) -> Result<(Router, Vec<Upstream>), BuildError> {
    let mut upstreams = Vec::new();
    for ts in stagings {
        let spawn_failed = |error: std::io::Error| {
            BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_SPAWN_FAILED,
                &[ts.describe(), error.to_string()],
            ))
        };
        let port = free_port().map_err(spawn_failed)?;
        let upstream = Upstream::local(port)
            .timeout(ts.timeout)
            .shutdown_grace(ts.shutdown_timeout)
            .supervise_with(ts.command_factory(), RestartPolicy::new(ts.max_restarts))
            .map_err(spawn_failed)?;
        if !upstream.wait_ready(ts.ready_timeout).await {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_NOT_READY,
                &[
                    ts.describe(),
                    port.to_string(),
                    format!("{:?}", ts.ready_timeout),
                ],
            )));
        }
        upstreams.push(upstream.clone());
        let handler = move |req: Request<Body>| {
            let upstream = upstream.clone();
            async move { upstream.forward(req).await }
        };
        router = router
            .route(&ts.prefix, any(handler.clone()))
            .route(&format!("{}/{{*path}}", ts.prefix), any(handler));
    }
    Ok((router, upstreams))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serial_test::serial;
    use tokio::net::TcpListener;

    use crate::{app::RuniqueApp, config::RuniqueConfig};

    /// `/api/slow` answers after 1.5 s; on stdin closed, the server finishes
    /// its requests, writes `clean` next to itself, and quits.
    const SERVER: &str = r#"
import { createServer } from 'node:http';
import { writeFileSync } from 'node:fs';

const server = createServer((req, res) => {
  const reply = () => res.end('slow done');
  if (req.url === '/api/slow') setTimeout(reply, 1500); else reply();
});
server.listen(Number(process.env.RUNIQUE_PROXY_PORT), '127.0.0.1');

process.stdin.on('close', () => {
  server.close(() => {
    writeFileSync(new URL('./stopped.txt', import.meta.url), 'clean');
    process.exit(0);
  });
});
process.stdin.resume();
"#;

    fn node_installed() -> bool {
        std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    }

    #[tokio::test]
    #[serial]
    async fn a_stop_lets_the_forwarded_request_finish_then_node_quits_cleanly() {
        if !node_installed() {
            eprintln!("node absent: test skipped");
            return;
        }
        let dir = std::env::temp_dir().join(format!("runique-ts-stop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let entry = dir.join("main.mjs");
        std::fs::write(&entry, SERVER).unwrap();
        let marker = dir.join("stopped.txt");
        let _ = std::fs::remove_file(&marker);

        let mut config = RuniqueConfig::from_env();
        config.dev = true;
        config.server.secret_key = "a-long-enough-test-secret-key-for-production-0123456789".into();
        let app = RuniqueApp::builder(config)
            .with_database(sea_orm::Database::connect("sqlite::memory:").await.unwrap())
            .with_typescript("/api", |ts| {
                ts.entry(&entry).shutdown_timeout(Duration::from_secs(10))
            })
            .build()
            .await
            .expect("app builds");

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let server = app.serve_until(listener, async {
            let _ = stopped.await;
        });

        let client = async {
            let slow = tokio::spawn(async move {
                reqwest::get(format!("http://{addr}/api/slow"))
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap()
            });
            // The request is in flight, Node holds it: the stop comes now.
            tokio::time::sleep(Duration::from_millis(400)).await;
            stop.send(()).unwrap();
            slow.await.unwrap()
        };

        let (served, answer) = tokio::time::timeout(Duration::from_secs(30), async {
            tokio::join!(server, client)
        })
        .await
        .expect("stopped in time");
        assert!(served.is_ok());
        // Answered by Node, not cut by the stop.
        assert_eq!(answer, "slow done");
        // Node quit on its own (stdin closed), not killed.
        assert_eq!(std::fs::read_to_string(&marker).unwrap(), "clean");
        let _ = std::fs::remove_dir_all(dir);
    }
}
