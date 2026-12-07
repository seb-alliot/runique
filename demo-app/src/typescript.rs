//! The TypeScript API served under `/api`, handed to `with_typescript` by
//! `main`: Runique starts `node server/main.ts` (from `demo-app/`), forwards
//! to it only once the socket on its port is checked to be its own, and
//! stops it with the site.
use std::time::Duration;

use runique::app::staging::TypeScriptStaging;

/// Every setting written out, none left to a default. No `.env(...)`: Node
/// gets none of the site's secrets, only its port and the proxy's secret.
pub fn config(ts: TypeScriptStaging) -> TypeScriptStaging {
    ts.program("node")
        .entry("server/main.ts")
        // A request held past it gets a 504 instead of holding a worker.
        .timeout(Duration::from_secs(10))
        .ready_timeout(Duration::from_secs(10))
        .shutdown_timeout(Duration::from_secs(5))
        .max_restarts(3)
}
