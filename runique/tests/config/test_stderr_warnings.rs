//! Les avertissements de `from_env` partent sur stderr. Chaque cas relance ce
//! binaire de test sur une seule fonction « enfant » (variable
//! `RUNIQUE_STDERR_CHILD`) avec un environnement choisi, et lit son stderr :
//! aucun `set_var` dans le processus du test, aucun test série nécessaire.

use std::process::Command;

use runique::config::{RuniqueConfig, server::ServerConfig};

const STRONG_KEY: &str = "kZ9!xQ2_7pLmW4vR8nB1tY6cD3eF0sHj";

fn is_child() -> bool {
    std::env::var_os("RUNIQUE_STDERR_CHILD").is_some()
}

#[test]
fn child_server_from_env() {
    if is_child() {
        let _ = ServerConfig::from_env();
    }
}

#[test]
fn child_app_from_env() {
    if is_child() {
        let _ = RuniqueConfig::from_env();
    }
}

/// Le stderr de la fonction enfant `child`, lancée avec exactement `envs` de
/// plus et `removed` de moins.
fn stderr_of(child: &str, envs: &[(&str, &str)], removed: &[&str]) -> String {
    let module = module_path!().split_once("::").unwrap().1;
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.args([
        &format!("{module}::{child}"),
        "--exact",
        "--nocapture",
        "--test-threads=1",
    ])
    .env("RUNIQUE_STDERR_CHILD", "1");
    for key in removed {
        cmd.env_remove(key);
    }
    for (key, value) in envs {
        cmd.env(key, value);
    }
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("1 passed"),
        "the child test did not run: {stdout}"
    );
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn the_default_secret_key_is_warned_about() {
    let stderr = stderr_of("child_server_from_env", &[], &["SECRET_KEY"]);
    assert!(stderr.contains("SECRET_KEY"), "{stderr}");
}

#[test]
fn an_explicit_secret_key_is_not_warned_about() {
    let stderr = stderr_of("child_server_from_env", &[("SECRET_KEY", STRONG_KEY)], &[]);
    assert!(!stderr.contains("SECRET_KEY"), "{stderr}");
}

#[test]
fn explicitly_writing_the_default_secret_key_is_warned_about() {
    let stderr = stderr_of(
        "child_server_from_env",
        &[("SECRET_KEY", "default_secret_key")],
        &[],
    );
    assert!(stderr.contains("SECRET_KEY"), "{stderr}");
}

#[test]
fn an_unknown_runique_env_is_warned_about() {
    let stderr = stderr_of(
        "child_app_from_env",
        &[("RUNIQUE_ENV", "weird"), ("SECRET_KEY", STRONG_KEY)],
        &[],
    );
    assert!(stderr.contains("\"weird\""), "{stderr}");
}

#[test]
fn a_known_runique_env_is_not_warned_about() {
    for value in ["dev", "prod", "DEV", " prod "] {
        let stderr = stderr_of(
            "child_app_from_env",
            &[("RUNIQUE_ENV", value), ("SECRET_KEY", STRONG_KEY)],
            &[],
        );
        assert!(!stderr.contains(&format!("{value:?}")), "{value}: {stderr}");
    }
}

#[test]
fn an_unset_runique_env_is_not_warned_about() {
    let stderr = stderr_of(
        "child_app_from_env",
        &[("SECRET_KEY", STRONG_KEY)],
        &["RUNIQUE_ENV"],
    );
    assert!(!stderr.contains("RUNIQUE_ENV"), "{stderr}");
}
