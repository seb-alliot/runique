//! The password hashed, by a built-in algorithm or by the one of the project.
use std::io::Write;

use anyhow::Result;
use runique_i18n::{t, tf};

use super::wizard_steps::AlgoChoice;
use crate::utils::password::{BaseHash, Manual};

// ─── Hashing ──────────────────────────────────────────────────────────────────

pub(super) fn hash_password(password: &str, algo: &AlgoChoice) -> Result<String, String> {
    let hasher = BaseHash::new();
    match algo {
        AlgoChoice::Argon2 => hasher.hash(password, &Manual::Argon2),
        AlgoChoice::Bcrypt => hasher.hash(password, &Manual::Bcrypt),
        AlgoChoice::Scrypt => hasher.hash(password, &Manual::Scrypt),
        AlgoChoice::Custom(path) => hash_via_provider(password, path),
    }
}

fn hash_via_provider(password: &str, provider_path: &str) -> Result<String, String> {
    use std::{
        path::Path,
        process::{Command, Stdio},
    };

    // Verify that the path is an existing and executable file — no shell injection
    let path = Path::new(provider_path);
    if !path.exists() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_FOUND,
            &[provider_path],
        ));
    }
    if !path.is_file() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_NOT_A_FILE,
            &[provider_path],
        ));
    }
    if path.is_symlink() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_SYMLINK,
            &[provider_path],
        ));
    }

    use std::{sync::mpsc, thread};
    const PROVIDER_TIMEOUT_SECS: u64 = 10;

    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_LAUNCH_FAILED,
                &[provider_path.to_string(), e.to_string()],
            )
        })?;

    // A provider that exits before reading stdin makes this write fail with
    // BrokenPipe depending on scheduling: its exit status is the real answer,
    // so the write error is only reported once the status is known.
    let write_result = match child.stdin.as_mut() {
        Some(stdin) => stdin.write_all(password.as_bytes()),
        None => Ok(()),
    };
    // Explicitly close stdin to signal EOF to the child process
    drop(child.stdin.take());

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });

    let output = rx
        .recv_timeout(std::time::Duration::from_secs(PROVIDER_TIMEOUT_SECS))
        .map_err(|_| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_TIMEOUT,
                &[provider_path.to_string(), PROVIDER_TIMEOUT_SECS.to_string()],
            )
        })?
        .map_err(|e| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_WAIT_FAILED,
                &[e],
            )
        })?;

    if !output.status.success() {
        return Err(tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_EXIT_CODE,
            &[format!("{:?}", output.status.code())],
        ));
    }
    write_result.map_err(|e| {
        tf(
            runique_i18n::keys::cli::superuser::error::PROVIDER_STDIN_FAILED,
            &[e],
        )
    })?;

    let hashed = String::from_utf8(output.stdout)
        .map(|s| s.trim().to_string())
        .map_err(|e| {
            tf(
                runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_INVALID,
                &[e],
            )
        })?;
    if hashed.is_empty() {
        return Err(
            t(runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_EMPTY).into_owned(),
        );
    }
    Ok(hashed)
}

/// Written from cargo-mutants survivors (2026-10-02): the hashing half of the
/// wizard, which runs without a terminal.
#[cfg(test)]
mod hashing_tests {
    use super::*;

    #[test]
    fn labels_name_the_algorithm() {
        assert_eq!(AlgoChoice::Argon2.label(), "Argon2");
        assert_eq!(AlgoChoice::Bcrypt.label(), "Bcrypt");
        assert_eq!(AlgoChoice::Scrypt.label(), "Scrypt");
        assert_eq!(
            AlgoChoice::Custom("/bin/h".into()).label(),
            "Custom (/bin/h)"
        );
    }

    #[test]
    fn argon2_gives_a_verifiable_hash() {
        let hash = hash_password("s3cret-pass", &AlgoChoice::Argon2).unwrap();
        assert!(hash.starts_with("$argon2"), "{hash}");
        assert!(BaseHash::new().verify("s3cret-pass", &hash));
    }

    /// Another process writes the file. Opened for writing here, it could be
    /// inherited by a process that another test starts at the same time, and
    /// Linux refuses to run a file still open for writing ("Text file busy").
    #[cfg(unix)]
    fn script(dir: &std::path::Path, name: &str, body: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        let written = std::process::Command::new("sh")
            .args(["-c", r#"printf '#!/bin/sh\n%s\n' "$1" > "$2""#, "sh", body])
            .arg(&path)
            .status()
            .unwrap();
        assert!(written.success(), "{written}");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[cfg(unix)]
    #[test]
    fn a_provider_gets_the_password_on_stdin_and_its_answer_is_the_hash() {
        let dir = std::env::temp_dir().join(format!("rq_provider_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        let echo = script(&dir, "echo.sh", "read pw; printf '  hashed:%s\\n' \"$pw\"");
        assert_eq!(hash_via_provider("pa ss", &echo).unwrap(), "hashed:pa ss");
        let silent = script(&dir, "silent.sh", "read pw; printf '  \\n'");
        assert_eq!(
            hash_via_provider("pa ss", &silent).unwrap_err(),
            t(runique_i18n::keys::cli::superuser::error::PROVIDER_OUTPUT_EMPTY)
        );
        let failing = script(&dir, "fail.sh", "exit 3");
        let error = hash_via_provider("x", &failing).unwrap_err();
        assert!(error.contains("exit code"), "{error}");

        assert!(
            hash_via_provider("x", &dir.join("none").to_string_lossy())
                .unwrap_err()
                .contains("not found")
        );
        assert!(
            hash_via_provider("x", &dir.to_string_lossy())
                .unwrap_err()
                .contains("not a file")
        );
        let link = dir.join("link.sh");
        std::os::unix::fs::symlink(&echo, &link).unwrap();
        assert!(
            hash_via_provider("x", &link.to_string_lossy())
                .unwrap_err()
                .contains("symbolic link")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
