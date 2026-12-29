//! The environment variables given to the process, and the default limits.
use std::time::Duration;

use super::proxy::headers::RUNIQUE_PREFIX;

/// Environment variable giving a spawned process the secret.
pub const SECRET_ENV: &str = "RUNIQUE_SUBPROCESS_SECRET";
/// Environment variable giving a spawned process the port to listen on.
pub const PORT_ENV: &str = "RUNIQUE_SUBPROCESS_PORT";
/// Prefixes of the headers [`Upstream::accept_header`] refuses: Runique's own,
/// and those a proxy writes about the request it received (`X-Forwarded-For`,
/// `X-Original-URL`…), the user it signed in (`Remote-User`,
/// `X-Auth-Request-Email`…) or the TLS connection (`X-SSL-Client-Verify`…).
pub(super) const RESERVED_PREFIXES: [&str; 9] = [
    RUNIQUE_PREFIX,
    "x-forwarded",
    "x-original-",
    "x-envoy-",
    "remote-",
    "x-remote-",
    "x-auth-request-",
    "x-ssl-",
    "ssl-client-",
];
/// Body limit when no engine is reachable (never in a built app): 1 MB.
pub(super) const FALLBACK_BODY_LIMIT: usize = 1024 * 1024;
pub(super) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
pub(super) const DEFAULT_SHUTDOWN_GRACE: Duration = Duration::from_secs(5);
