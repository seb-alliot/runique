//! The names a project cannot take.
use anyhow::Result;
use runique_i18n::{t, tf};

/// Names a project can't take, compared lowercase with `-` read as `_`:
/// cargo refuses Rust's keywords and built-in crates, and its own build
/// folders; Windows refuses its device names as folders; and the generated
/// workspace already holds a `migration` crate and depends on `runique`.
const RESERVED_NAMES: &[&str] = &[
    // Rust keywords, reserved ones included
    "abstract",
    "as",
    "async",
    "await",
    "become",
    "box",
    "break",
    "const",
    "continue",
    "crate",
    "do",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "final",
    "fn",
    "for",
    "gen",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "macro",
    "match",
    "mod",
    "move",
    "mut",
    "override",
    "priv",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "try",
    "type",
    "typeof",
    "unsafe",
    "unsized",
    "use",
    "virtual",
    "where",
    "while",
    "yield",
    // Rust's built-in crates
    "alloc",
    "core",
    "proc_macro",
    "std",
    "test",
    // cargo's build folders
    "build",
    "deps",
    "examples",
    "incremental",
    // Windows device names
    "aux",
    "con",
    "nul",
    "prn",
    "com1",
    "com2",
    "com3",
    "com4",
    "com5",
    "com6",
    "com7",
    "com8",
    "com9",
    "lpt1",
    "lpt2",
    "lpt3",
    "lpt4",
    "lpt5",
    "lpt6",
    "lpt7",
    "lpt8",
    "lpt9",
    // The generated workspace
    "migration",
    "runique",
];

pub(super) fn validate_project_name(name: &str) -> Result<()> {
    if name.is_empty() {
        anyhow::bail!(
            "{}",
            t(runique_i18n::keys::cli::new_project::error::NAME_EMPTY)
        );
    }
    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
    {
        anyhow::bail!(
            "{}",
            t(runique_i18n::keys::cli::new_project::error::NAME_INVALID)
        );
    }
    if name.starts_with('-') {
        anyhow::bail!(
            "{}",
            t(runique_i18n::keys::cli::new_project::error::NAME_DASH)
        );
    }
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        anyhow::bail!(
            "{}",
            t(runique_i18n::keys::cli::new_project::error::NAME_DIGIT)
        );
    }
    let normalized = name.to_lowercase().replace('-', "_");
    if RESERVED_NAMES.contains(&normalized.as_str()) {
        anyhow::bail!(
            "{}",
            tf(
                runique_i18n::keys::cli::new_project::error::NAME_RESERVED,
                &[name]
            )
        );
    }
    Ok(())
}

/// Written from cargo-mutants survivors (2026-10-02): the name becomes a
/// directory, so nothing that could leave the current one may pass.
#[cfg(test)]
mod name_tests {
    use super::validate_project_name;

    #[test]
    fn only_plain_names_are_accepted() {
        for ok in ["blog", "my_app", "my-app-2", "Été"] {
            assert!(validate_project_name(ok).is_ok(), "{ok}");
        }
        for bad in ["", "../escape", "a/b", "a b", "a.b", "-flag", "C:\\x"] {
            assert!(validate_project_name(bad).is_err(), "{bad:?}");
        }
    }

    /// Accepted by the character check, refused by cargo, Windows or the
    /// generated workspace: refused here instead, before any folder exists.
    #[test]
    fn reserved_names_are_refused_whatever_their_case_or_dash() {
        for bad in [
            "test",
            "std",
            "Core",
            "proc-macro",
            "proc_macro",
            "fn",
            "self",
            "deps",
            "CON",
            "nul",
            "lpt1",
            "migration",
            "Runique",
            "1app",
        ] {
            assert!(validate_project_name(bad).is_err(), "{bad:?}");
        }
        for ok in [
            "tests",
            "my_test",
            "testing",
            "app1",
            "console",
            "migrations",
        ] {
            assert!(validate_project_name(ok).is_ok(), "{ok:?}");
        }
    }
}
