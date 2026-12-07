//! `with_typescript`: a TypeScript API (Node, Bun, Deno…) served under a
//! prefix of the site, behind every Runique middleware.
use std::{path::PathBuf, sync::Arc, time::Duration};

use tokio::process::Command;

use crate::{errors::build::BuildError, proxy::supervise::CommandFactory, translation::tf};

/// What `with_typescript` starts and where it is mounted.
///
/// ```rust,ignore
/// RuniqueApp::builder(config)
///     .with_typescript("/api", |ts| ts)                       // node server/main.ts
///     .with_typescript("/jobs", |ts| ts.program("bun").entry("jobs/main.ts"))
/// ```
#[derive(Debug, Clone)]
pub struct TypeScriptStaging {
    pub(crate) prefix: String,
    pub(crate) program: String,
    pub(crate) entry: PathBuf,
    pub(crate) args: Vec<String>,
    pub(crate) envs: Vec<(String, String)>,
    pub(crate) timeout: Duration,
    pub(crate) ready_timeout: Duration,
    pub(crate) shutdown_timeout: Duration,
    pub(crate) max_restarts: u32,
}

impl TypeScriptStaging {
    /// `node server/main.ts`, 30 s per request, 10 s to start listening,
    /// restarted 3 times in a row at most.
    pub(crate) fn new(prefix: &str) -> Self {
        Self {
            prefix: normalize_prefix(prefix),
            program: "node".into(),
            entry: PathBuf::from("server/main.ts"),
            args: Vec::new(),
            envs: Vec::new(),
            timeout: Duration::from_secs(30),
            ready_timeout: Duration::from_secs(10),
            shutdown_timeout: Duration::from_secs(5),
            max_restarts: 3,
        }
    }

    /// The file the program runs, relative to where the app is started
    /// (`server/main.ts` by default).
    #[must_use]
    pub fn entry(mut self, path: impl Into<PathBuf>) -> Self {
        self.entry = path.into();
        self
    }

    /// The program that runs the entry: `node` by default, `bun`, `deno`…
    #[must_use]
    pub fn program(mut self, program: &str) -> Self {
        self.program = program.to_string();
        self
    }

    /// An argument placed before the entry (`--watch`, `run`…).
    #[must_use]
    pub fn arg(mut self, arg: &str) -> Self {
        self.args.push(arg.to_string());
        self
    }

    /// A variable given to the process, even one whose name looks secret
    /// (inherited ones holding `SECRET`, `PASSWORD` or `TOKEN` are not).
    #[must_use]
    pub fn env(mut self, name: &str, value: &str) -> Self {
        self.envs.push((name.to_string(), value.to_string()));
        self
    }

    /// Longest wait for a response's headers (30 s by default): past it, 504.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Longest wait for the process to listen at start (10 s by default):
    /// past it, `build()` fails.
    #[must_use]
    pub fn ready_timeout(mut self, timeout: Duration) -> Self {
        self.ready_timeout = timeout;
        self
    }

    /// Time the process gets to quit when the app stops (5 s by default),
    /// once the server has finished its own requests: its stdin is closed,
    /// then it is killed past this delay.
    #[must_use]
    pub fn shutdown_timeout(mut self, timeout: Duration) -> Self {
        self.shutdown_timeout = timeout;
        self
    }

    /// Restarts in a row before giving up (3 by default; 0: never). Past it,
    /// the prefix answers 503 until the app restarts.
    #[must_use]
    pub fn max_restarts(mut self, restarts: u32) -> Self {
        self.max_restarts = restarts;
        self
    }

    /// Builds the command again for each (re)start.
    pub(crate) fn command_factory(&self) -> CommandFactory {
        let program = self.program.clone();
        let args = self.args.clone();
        let entry = self.entry.clone();
        let envs = self.envs.clone();
        Arc::new(move || {
            let mut command = Command::new(&program);
            command.args(&args).arg(&entry);
            for (name, value) in &envs {
                command.env(name, value);
            }
            command
        })
    }

    /// `program entry`, as the messages name it.
    pub(crate) fn describe(&self) -> String {
        format!("{} {}", self.program, self.entry.display())
    }
}

/// `api`, `/api`, `/api/` all give `/api`.
fn normalize_prefix(raw: &str) -> String {
    format!("/{}", raw.trim().trim_matches('/'))
}

/// One prefix inside the other, or the same: one would hide the other.
fn overlaps(a: &str, b: &str) -> bool {
    let a = a.trim_end_matches('/');
    let b = b.trim_end_matches('/');
    a == b || a.starts_with(&format!("{b}/")) || b.starts_with(&format!("{a}/"))
}

/// Every prefix is a real path, and none hides another one or a path Runique
/// already serves (`taken`: static files, media, admin).
pub(crate) fn validate(stagings: &[TypeScriptStaging], taken: &[String]) -> Result<(), BuildError> {
    for (i, ts) in stagings.iter().enumerate() {
        if ts.prefix == "/" || ts.prefix.contains(['{', '}', '*']) {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_PREFIX_INVALID,
                &[ts.prefix.as_str()],
            )));
        }
        let others = stagings[..i].iter().map(|o| o.prefix.as_str());
        let reserved = taken.iter().map(String::as_str).filter(|p| !p.is_empty());
        if let Some(other) = others.chain(reserved).find(|o| overlaps(&ts.prefix, o)) {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_PREFIX_CONFLICT,
                &[ts.prefix.as_str(), other],
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefixes(list: &[&str]) -> Vec<TypeScriptStaging> {
        list.iter().map(|p| TypeScriptStaging::new(p)).collect()
    }

    #[test]
    fn a_prefix_is_written_one_way() {
        for raw in ["api", "/api", "/api/", " /api "] {
            assert_eq!(TypeScriptStaging::new(raw).prefix, "/api");
        }
        assert_eq!(TypeScriptStaging::new("/v1/api/").prefix, "/v1/api");
    }

    #[test]
    fn the_root_and_route_patterns_are_refused() {
        for raw in ["/", "", "/api/{id}", "/api/*rest"] {
            assert!(validate(&prefixes(&[raw]), &[]).is_err(), "{raw}");
        }
    }

    #[test]
    fn a_prefix_may_not_hide_another_nor_a_runique_path() {
        let taken = ["/static".to_string(), "/media".to_string(), "/admin".into()];
        assert!(validate(&prefixes(&["/api", "/jobs"]), &taken).is_ok());
        assert!(validate(&prefixes(&["/api", "/api"]), &taken).is_err());
        assert!(validate(&prefixes(&["/api", "/api/v2"]), &taken).is_err());
        assert!(validate(&prefixes(&["/static"]), &taken).is_err());
        assert!(validate(&prefixes(&["/admin/ts"]), &taken).is_err());
        // A shared start that isn't a path segment is no overlap.
        assert!(validate(&prefixes(&["/staticky", "/apiv2"]), &["/api".into()]).is_ok());
        // An empty reserved path (admin off) reserves nothing.
        assert!(validate(&prefixes(&["/api"]), &[String::new()]).is_ok());
    }

    #[test]
    fn the_command_carries_program_args_entry_and_env() {
        let ts = TypeScriptStaging::new("/api")
            .program("bun")
            .arg("--smol")
            .entry("jobs/main.ts")
            .env("API_TOKEN", "t");
        let command = (ts.command_factory())();
        let std = command.as_std();
        assert_eq!(std.get_program(), "bun");
        let args: Vec<_> = std.get_args().collect();
        assert_eq!(args, ["--smol", "jobs/main.ts"]);
        let envs: Vec<_> = std.get_envs().collect();
        assert_eq!(envs, [("API_TOKEN".as_ref(), Some("t".as_ref()))]);
        assert_eq!(ts.describe(), "bun jobs/main.ts");
    }

    #[test]
    fn defaults_are_node_server_main_three_restarts() {
        let ts = TypeScriptStaging::new("/api");
        assert_eq!(ts.describe(), "node server/main.ts");
        assert_eq!(ts.max_restarts, 3);
        assert_eq!(ts.timeout, Duration::from_secs(30));
        assert_eq!(ts.ready_timeout, Duration::from_secs(10));
        assert_eq!(ts.shutdown_timeout, Duration::from_secs(5));
    }
}
