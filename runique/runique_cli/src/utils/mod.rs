//! What the commands take from `runique::utils`, copied so that the command
//! builds without the framework; and what the commands at the root of the
//! crate share: the migration crate of a project (`init_migrate`).
#[cfg(test)]
mod env_lookup;
pub(crate) mod init_migrate;
mod lock;
mod packages_named;
pub mod password;
mod refusal;
mod user_pk_reference;

#[cfg(test)]
pub(crate) use env_lookup::env_lookup;
pub(crate) use lock::{Locked, lock_project};
pub(crate) use packages_named::packages_named;
pub(crate) use refusal::{About, Refusal};
pub(crate) use user_pk_reference::user_pk_reference;

pub(crate) mod aliases {
    /// The connection the commands work on.
    pub(crate) type ADb = sea_orm::DatabaseConnection;
}

pub(crate) mod config {
    pub(crate) mod env {
        /// Reads a yes/no value, whatever its case and surrounding spaces: `true`,
        /// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
        ///
        /// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
        /// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
        #[must_use]
        pub fn flag_from(value: &str) -> Option<bool> {
            match value.trim().to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Some(true),
                "false" | "0" | "no" | "off" => Some(false),
                _ => None,
            }
        }
    }
}

/// Runs a test again in a child process, for what a thread can't see of
/// itself: what the process writes to its own stdout and stderr, its working
/// folder, its environment, and the lock files it waits on.
#[cfg(test)]
pub(crate) mod child {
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
}

#[cfg(test)]
mod tests {
    use super::config::env::flag_from;

    #[test]
    fn the_true_words_read_as_true() {
        for word in ["true", "1", "yes", "on"] {
            assert_eq!(flag_from(word), Some(true), "{word}");
        }
    }

    #[test]
    fn the_false_words_read_as_false() {
        for word in ["false", "0", "no", "off"] {
            assert_eq!(flag_from(word), Some(false), "{word}");
        }
    }

    #[test]
    fn case_and_surrounding_spaces_do_not_matter() {
        assert_eq!(flag_from("True"), Some(true));
        assert_eq!(flag_from("  YES\t"), Some(true));
        assert_eq!(flag_from(" OFF "), Some(false));
        assert_eq!(flag_from("\nFalse"), Some(false));
    }

    #[test]
    fn anything_else_is_not_a_flag() {
        for word in ["", " ", "2", "-1", "y", "n", "enabled", "truee", "on off"] {
            assert_eq!(flag_from(word), None, "{word:?}");
        }
    }
}
