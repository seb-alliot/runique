use tracing_test::traced_test;

use super::RuniqueError;
use crate::{
    errors::types::build_error::BuildError,
    translation::{Lang, with_lang},
};

/// One captured line at `level` carrying `message`.
fn logged(lines: &[&str], level: &str, message: &str) -> Result<(), String> {
    if lines
        .iter()
        .any(|line| line.contains(level) && line.contains(message))
    {
        Ok(())
    } else {
        Err(format!("no {level} line with {message:?} in {lines:#?}"))
    }
}

#[traced_test]
#[tokio::test]
async fn each_kind_is_logged_at_its_level_with_its_message() {
    // In English, whatever language another test has set for the process.
    with_lang(Lang::En, async {
        RuniqueError::Build(BuildError::validation("v")).log();
        RuniqueError::Internal.log();
        RuniqueError::Forbidden.log();
        RuniqueError::NotFound.log();
        RuniqueError::Validation("champ".into()).log();
        RuniqueError::Database("perdue".into()).log();
        RuniqueError::Io("disque".into()).log();
        RuniqueError::Template {
            message: "tmpl".into(),
            line: None,
            template: None,
        }
        .log();
        RuniqueError::Custom {
            message: "msg".into(),
            source: Some(std::sync::Arc::new(std::io::Error::other("cause"))),
        }
        .log();
    })
    .await;

    for (level, message) in [
        ("ERROR", "Build error: Build validation failed"),
        ("ERROR", "Internal error"),
        ("INFO", "Access forbidden"),
        ("INFO", "Resource not found"),
        ("INFO", "Validation error: champ"),
        ("ERROR", "Database error: perdue"),
        ("ERROR", "IO error: disque"),
        ("ERROR", "Template error: tmpl"),
        ("ERROR", "Custom error: msg"),
        ("ERROR", "Source: cause"),
    ] {
        logs_assert(|lines: &[&str]| logged(lines, level, message));
    }
}

#[traced_test]
#[test]
fn an_error_without_a_source_logs_no_source_line() {
    RuniqueError::Custom {
        message: "msg".into(),
        source: None,
    }
    .log();
    logs_assert(|lines: &[&str]| match lines.len() {
        1 => Ok(()),
        n => Err(format!("{n} lines: {lines:#?}")),
    });
}
