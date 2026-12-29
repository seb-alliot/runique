//! A test run again in a process of its own.
use std::{
    path::Path,
    process::{Command, Stdio},
};

const CASE: &str = "RUNIQUE_CLI_TEST_CHILD";

pub(crate) struct Ran {
    pub(crate) success: bool,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

/// The case a child test was started for. `None` in a normal run, where
/// the child test does nothing.
pub(crate) fn case() -> Option<String> {
    std::env::var(CASE).ok()
}

/// The command that starts `test` (its `module_path!()` followed by its
/// name) alone, for `case`, in `dir`, with no terminal to ask and
/// without `NO_COLOR`.
pub(crate) fn command(test: &str, case: &str, dir: &Path) -> Command {
    let name = test.split_once("::").map_or(test, |(_, rest)| rest);
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env_remove("NO_COLOR")
        .env(CASE, case)
        .current_dir(dir)
        .stdin(Stdio::null());
    command
}

pub(crate) fn run(test: &str, case: &str, dir: &Path, env: &[(&str, &str)]) -> Ran {
    let mut command = command(test, case, dir);
    command.envs(env.iter().copied());
    let output = command.output().unwrap();
    Ran {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}
