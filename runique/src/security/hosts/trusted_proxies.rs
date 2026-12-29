use std::net::{IpAddr, Ipv4Addr};

use axum::{body::Body, extract::State, http::Request, middleware::Next, response::Response};

use crate::{aliases::AEngine, config::server::domains::TrustedProxies};

/// Real client IP extracted from the request after proxy chain validation.
///
/// Injected into extensions by `trusted_proxies_middleware`.
/// Access in handlers via `Extension<ClientIp>`.
#[derive(Clone, Debug, Copy)]
pub struct ClientIp(pub IpAddr);

/// Normalizes IPv4-mapped IPv6 addresses (`::ffff:a.b.c.d`) to plain IPv4 so a
/// dual-stack socket's mapped peers still match the IPv4 trusted-proxy CIDRs.
/// Uses `to_ipv4_mapped` (not `to_ipv4`) so genuine IPv6 like `::1` is left intact.
fn canonicalize_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        },
        v4 => v4,
    }
}

// ─── TrustedProxies ──────────────────────────────────────────────────────────

impl TrustedProxies {
    /// Extracts the real client IP from the request.
    ///
    /// Algorithm:
    ///   1. If the direct connection IP (conn_ip) is not trusted, return it directly.
    ///   2. Otherwise, parse `X-Forwarded-For` and walk from right to left,
    ///      skipping trusted proxies, to find the first untrusted IP.
    ///   3. If all XFF entries are trusted, fall back to the direct peer.
    pub fn extract_client_ip(&self, req: &Request<Body>, conn_ip: Option<IpAddr>) -> IpAddr {
        // No socket peer info (tests / non-socket contexts): we cannot verify the
        // request actually transited a trusted proxy, so X-Forwarded-For — which is
        // fully client-controlled — must NOT be trusted. Return loopback without
        // ever reading the header, so a missing ConnectInfo can't enable spoofing.
        let Some(conn_ip_value) = conn_ip else {
            return IpAddr::V4(Ipv4Addr::LOCALHOST);
        };
        let conn_ip_value = canonicalize_ip(conn_ip_value);

        // Direct connection from a non-proxy: the peer IS the client, ignore XFF.
        if !self.is_trusted(&conn_ip_value) {
            return conn_ip_value;
        }

        // Every `X-Forwarded-For` line, in order: a proxy that adds its own line
        // instead of extending the client's leaves the client's first, and
        // reading that one alone would take the forged address for the client.
        let xff: Vec<&str> = req
            .headers()
            .get_all("x-forwarded-for")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|s| s.split(','))
            .map(str::trim)
            .collect();

        // Walk from rightmost (last proxy) to leftmost (client)
        for entry in xff.iter().rev() {
            // An entry that isn't an address (`ip:port`, anything else) hides
            // which hop wrote it. Skipping it would hand the choice to the next
            // one on the left, which the client may have written itself.
            let Ok(ip) = entry.parse::<IpAddr>() else {
                return conn_ip_value;
            };
            let ip = canonicalize_ip(ip);
            if !self.is_trusted(&ip) {
                return ip;
            }
        }

        // An all-trusted chain contains no verifiable client address.
        conn_ip_value
    }
}

// ─── Middleware ───────────────────────────────────────────────────────────────

/// Resolves the real client IP via `TrustedProxies::extract_client_ip` and
/// inserts it into the request extensions as `ClientIp`, for downstream
/// extraction with `Extension<ClientIp>`.
pub async fn trusted_proxies_middleware(
    State(engine): State<AEngine>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    use std::net::SocketAddr;

    use axum::extract::ConnectInfo;

    let conn_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip());

    let client_ip = engine
        .config
        .server
        .domains
        .trusted_proxies
        .extract_client_ip(&req, conn_ip);
    req.extensions_mut().insert(ClientIp(client_ip));
    next.run(req).await
}

#[cfg(test)]
#[path = "tests/trusted_proxies.rs"]
mod tests;
