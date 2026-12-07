use std::time::Duration;

use runique::app::staging::TypeScriptStaging;

pub fn config(ts: TypeScriptStaging) -> TypeScriptStaging {
    ts.program("node")
        .entry("server/main.ts")
        // A request held past it gets a 504 instead of holding a worker.
        .timeout(Duration::from_secs(10))
        .ready_timeout(Duration::from_secs(10))
        .shutdown_timeout(Duration::from_secs(5))
        .max_restarts(3)
}
