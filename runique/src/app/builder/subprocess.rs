use std::net::Ipv4Addr;

use axum::{Router, body::Body, http::Request, routing::any};

use crate::{
    errors::types::build_error::BuildError,
    subprocess::{
        SubProcessStaging, Upstream, free_port, process::supervise::RestartPolicy,
        staging::header_refused,
    },
    translation::tf,
};

pub(super) async fn mount(
    mut router: Router,
    stagings: Vec<SubProcessStaging>,
) -> Result<(Router, Vec<Upstream>), BuildError> {
    let mut upstreams = Vec::new();
    for ts in stagings {
        let spawn_failed = |error: std::io::Error| {
            BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_SPAWN_FAILED,
                &[ts.describe(), error.to_string()],
            ))
        };
        let port = free_port(Ipv4Addr::LOCALHOST.into()).map_err(spawn_failed)?;
        let mut upstream = Upstream::local(port)
            .timeout(ts.timeout)
            .shutdown_grace(ts.shutdown_timeout);
        if ts.websockets {
            upstream = upstream.websockets();
        }
        for name in &ts.accepted_headers {
            upstream = upstream
                .accept_header(name)
                .map_err(|refused| header_refused(&ts, &refused))?;
        }
        let upstream = upstream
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
#[path = "tests/subprocess.rs"]
mod tests;
