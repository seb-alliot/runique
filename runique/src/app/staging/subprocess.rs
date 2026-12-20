use std::{path::PathBuf, sync::Arc, time::Duration};

use tokio::process::Command;

use crate::{
    errors::build::BuildError,
    subprocess::{
        HeaderRefused, PORT_ENV, SECRET_ENV, acceptable_header, supervise::CommandFactory,
    },
    translation::tf,
};

#[derive(Debug, Clone)]
pub struct SubProcessStaging {
    pub(crate) prefix: String,
    pub(crate) program: String,
    pub(crate) entry: Option<PathBuf>,
    pub(crate) args: Vec<String>,
    pub(crate) envs: Vec<(String, String)>,
    pub(crate) accepted_headers: Vec<String>,
    pub(crate) websockets: bool,
    pub(crate) timeout: Duration,
    pub(crate) ready_timeout: Duration,
    pub(crate) shutdown_timeout: Duration,
    pub(crate) max_restarts: u32,
}

impl SubProcessStaging {
    pub(crate) fn new(prefix: &str) -> Self {
        Self {
            prefix: normalize_prefix(prefix),
            program: "node".into(),
            entry: Some(PathBuf::from("server/main.ts")),
            args: Vec::new(),
            envs: Vec::new(),
            accepted_headers: Vec::new(),
            websockets: false,
            timeout: Duration::from_secs(30),
            ready_timeout: Duration::from_secs(10),
            shutdown_timeout: Duration::from_secs(5),
            max_restarts: 3,
        }
    }

    #[must_use]
    pub fn entry(mut self, path: impl Into<PathBuf>) -> Self {
        self.entry = Some(path.into());
        self
    }

    /// A program that runs alone, with no entry file: a compiled executable
    /// (`bun build --compile`, `deno compile`).
    #[must_use]
    pub fn executable(mut self, path: &str) -> Self {
        self.program = path.to_string();
        self.entry = None;
        self
    }

    #[must_use]
    pub fn program(mut self, program: &str) -> Self {
        self.program = program.to_string();
        self
    }

    #[must_use]
    pub fn arg(mut self, arg: &str) -> Self {
        self.args.push(arg.to_string());
        self
    }

    #[must_use]
    pub fn env(mut self, name: &str, value: &str) -> Self {
        self.envs.push((name.to_string(), value.to_string()));
        self
    }

    /// Lets one of the project's own headers (`X-Api-Version`…) through from the
    /// client; can be repeated. Any other that isn't standard is dropped. See
    /// [`Upstream::accept_header`](crate::subprocess::Upstream::accept_header).
    #[must_use]
    pub fn accept_header(mut self, name: &str) -> Self {
        self.accepted_headers.push(name.to_string());
        self
    }

    /// Lets WebSockets through to the program, which must check their `Origin`
    /// itself. See [`Upstream::websockets`](crate::subprocess::Upstream::websockets).
    #[must_use]
    pub fn websockets(mut self) -> Self {
        self.websockets = true;
        self
    }

    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    #[must_use]
    pub fn ready_timeout(mut self, timeout: Duration) -> Self {
        self.ready_timeout = timeout;
        self
    }

    #[must_use]
    pub fn shutdown_timeout(mut self, timeout: Duration) -> Self {
        self.shutdown_timeout = timeout;
        self
    }

    #[must_use]
    pub fn max_restarts(mut self, restarts: u32) -> Self {
        self.max_restarts = restarts;
        self
    }

    pub(crate) fn command_factory(&self) -> CommandFactory {
        let program = self.program.clone();
        let args = self.args.clone();
        let entry = self.entry.clone();
        let envs = self.envs.clone();
        Arc::new(move || {
            let mut command = Command::new(&program);
            command.args(&args);
            if let Some(entry) = &entry {
                command.arg(entry);
            }
            for (name, value) in &envs {
                command.env(name, value);
            }
            command
        })
    }

    pub(crate) fn describe(&self) -> String {
        match &self.entry {
            Some(entry) => format!("{} {}", self.program, entry.display()),
            None => self.program.clone(),
        }
    }
}

fn normalize_prefix(raw: &str) -> String {
    format!("/{}", raw.trim().trim_matches('/'))
}

fn overlaps(a: &str, b: &str) -> bool {
    let a = a.trim_end_matches('/');
    let b = b.trim_end_matches('/');
    a == b || a.starts_with(&format!("{b}/")) || b.starts_with(&format!("{a}/"))
}

pub(crate) fn validate(stagings: &[SubProcessStaging], taken: &[String]) -> Result<(), BuildError> {
    for (i, ts) in stagings.iter().enumerate() {
        if !prefix_is_valid(&ts.prefix) {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_PREFIX_INVALID,
                &[ts.prefix.as_str()],
            )));
        }
        validate_settings(ts)?;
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

/// `/` then segments, none empty, `.` or `..`, each made of unreserved URL
/// characters only.
fn prefix_is_valid(prefix: &str) -> bool {
    let Some(path) = prefix.strip_prefix('/') else {
        return false;
    };
    !path.is_empty()
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.~".contains(&b))
        })
}

/// The command can be started as written, its delays let it answer, the
/// variables it gets are valid and leave Runique's own alone, and so do the
/// headers it accepts.
fn validate_settings(ts: &SubProcessStaging) -> Result<(), BuildError> {
    let entry_valid = ts.entry.as_ref().is_none_or(|entry| {
        let entry = entry.as_os_str().as_encoded_bytes();
        !entry.is_empty() && !entry.contains(&0)
    });
    let command_valid = !ts.program.is_empty()
        && !ts.program.contains('\0')
        && entry_valid
        && ts.args.iter().all(|arg| !arg.contains('\0'));
    if !command_valid {
        return Err(BuildError::validation(tf(
            runique_i18n::keys::framework::build::error::TYPESCRIPT_COMMAND_INVALID,
            &[ts.prefix.as_str()],
        )));
    }
    if ts.timeout.is_zero() || ts.ready_timeout.is_zero() {
        return Err(BuildError::validation(tf(
            runique_i18n::keys::framework::build::error::TYPESCRIPT_TIMEOUT_ZERO,
            &[ts.prefix.as_str()],
        )));
    }
    for (name, value) in &ts.envs {
        let shown = name.escape_debug().to_string();
        if name.is_empty() || name.contains(['=', '\0']) || value.contains('\0') {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_ENV_INVALID,
                &[ts.prefix.as_str(), shown.as_str()],
            )));
        }
        if [SECRET_ENV, PORT_ENV]
            .iter()
            .any(|own| name.eq_ignore_ascii_case(own))
        {
            return Err(BuildError::validation(tf(
                runique_i18n::keys::framework::build::error::TYPESCRIPT_ENV_RESERVED,
                &[ts.prefix.as_str(), shown.as_str()],
            )));
        }
    }
    for name in &ts.accepted_headers {
        acceptable_header(name).map_err(|refused| header_refused(ts, &refused))?;
    }
    Ok(())
}

pub(crate) fn header_refused(ts: &SubProcessStaging, refused: &HeaderRefused) -> BuildError {
    BuildError::validation(tf(
        runique_i18n::keys::framework::build::error::TYPESCRIPT_HEADER_REFUSED,
        &[ts.prefix.clone(), refused.to_string()],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefixes(list: &[&str]) -> Vec<SubProcessStaging> {
        list.iter().map(|p| SubProcessStaging::new(p)).collect()
    }

    #[test]
    fn a_prefix_is_written_one_way() {
        for raw in ["api", "/api", "/api/", " /api "] {
            assert_eq!(SubProcessStaging::new(raw).prefix, "/api");
        }
        assert_eq!(SubProcessStaging::new("/v1/api/").prefix, "/v1/api");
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
        let ts = SubProcessStaging::new("/api")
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
    fn a_prefix_is_plain_path_segments() {
        for raw in ["/api", "/v1/api", "/a-b_c.d~e", "/API2"] {
            assert!(validate(&prefixes(&[raw]), &[]).is_ok(), "{raw}");
        }
        for raw in [
            "/api//x", "/api/./x", "/api/..", "/a b", "/api?x", "/api#x", "/%2e%2e", "/api:x", "/é",
        ] {
            assert!(validate(&prefixes(&[raw]), &[]).is_err(), "{raw}");
        }
    }

    #[test]
    fn a_command_that_cannot_be_started_as_written_is_refused() {
        let base = || SubProcessStaging::new("/api");
        for ts in [
            base().program(""),
            base().program("no\0de"),
            base().entry(""),
            base().entry("server/ma\0in.ts"),
            base().arg("--x\0"),
        ] {
            assert!(validate(std::slice::from_ref(&ts), &[]).is_err(), "{ts:?}");
        }
        assert!(validate(&[base().arg("")], &[]).is_ok());
    }

    #[test]
    fn a_zero_delay_is_refused() {
        let base = || SubProcessStaging::new("/api");
        assert!(validate(&[base().timeout(Duration::ZERO)], &[]).is_err());
        assert!(validate(&[base().ready_timeout(Duration::ZERO)], &[]).is_err());
        assert!(validate(&[base().shutdown_timeout(Duration::ZERO)], &[]).is_ok());
    }

    #[test]
    fn an_invalid_or_runique_s_variable_is_refused() {
        let base = || SubProcessStaging::new("/api");
        for (name, value) in [
            ("", "v"),
            ("A=B", "v"),
            ("A\0", "v"),
            ("A", "v\0"),
            (SECRET_ENV, "v"),
            (PORT_ENV, "80"),
            ("runique_subprocess_secret", "v"),
        ] {
            assert!(
                validate(&[base().env(name, value)], &[]).is_err(),
                "{name:?}"
            );
        }
        assert!(validate(&[base().env("NODE_ENV", "")], &[]).is_ok());
    }

    #[test]
    fn a_header_a_client_may_never_send_is_refused() {
        let base = || SubProcessStaging::new("/api");
        for name in [
            "X-Runique-User-Id",
            "x_forwarded_for",
            "Remote-User",
            "Connection",
            "",
            "two words",
        ] {
            assert!(
                validate(&[base().accept_header(name)], &[]).is_err(),
                "{name:?}"
            );
        }
        let own = base()
            .accept_header("X-Api-Version")
            .accept_header("X-Api-Key");
        assert!(validate(&[own], &[]).is_ok());
    }

    #[test]
    fn an_executable_runs_alone_with_no_entry() {
        let ts = SubProcessStaging::new("/api")
            .executable("./api")
            .arg("--quiet")
            .env("API_TOKEN", "t");
        let command = (ts.command_factory())();
        let std = command.as_std();
        assert_eq!(std.get_program(), "./api");
        let args: Vec<_> = std.get_args().collect();
        assert_eq!(args, ["--quiet"]);
        assert_eq!(ts.describe(), "./api");
        assert!(validate(std::slice::from_ref(&ts), &[]).is_ok());
    }

    #[test]
    fn an_empty_executable_is_refused_and_an_entry_comes_back_after_it() {
        let empty = SubProcessStaging::new("/api").executable("");
        assert!(validate(&[empty], &[]).is_err());
        let back = SubProcessStaging::new("/api")
            .executable("node")
            .entry("server/main.ts");
        assert_eq!(back.describe(), "node server/main.ts");
    }

    #[test]
    fn defaults_are_node_server_main_three_restarts() {
        let ts = SubProcessStaging::new("/api");
        assert_eq!(ts.describe(), "node server/main.ts");
        assert_eq!(ts.max_restarts, 3);
        assert_eq!(ts.timeout, Duration::from_secs(30));
        assert_eq!(ts.ready_timeout, Duration::from_secs(10));
        assert_eq!(ts.shutdown_timeout, Duration::from_secs(5));
    }
}
