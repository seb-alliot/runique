use anyhow::Result;
use runique_i18n::{keys::cli::makemigrations::error, tf};

use crate::{db::DatabaseEngine, migration::utils::MAX_NAME_LENGTH, utils::Refusal};

/// Refuses the run when `lines` names a key or an index whose name is too
/// long for the database, one line each. Never forced: Runique won't guess
/// a shorter name, so something has to be renamed.
pub(crate) fn refuse_long_names(lines: &[String]) -> Result<()> {
    if lines.is_empty() {
        return Ok(());
    }

    let engine = DatabaseEngine::from_lookup(|key| std::env::var(key).ok());
    eprintln!("\n{}", header(engine.as_ref()));
    for line in lines {
        eprintln!("{line}");
    }
    Err(Refusal::bare(error::LONG_IDENTIFIER_RENAME_REQUIRED).into())
}

fn header(engine: Option<&DatabaseEngine>) -> String {
    let engine = engine.map(DatabaseEngine::name).unwrap_or("unknown");
    let limit = MAX_NAME_LENGTH.to_string();
    tf(error::LONG_IDENTIFIER_DETECTED, &[engine, &limit])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_names_the_configured_engine_and_runique_limit() {
        let header = header(Some(&DatabaseEngine::PostgreSQL));

        assert!(header.contains("PostgreSQL"), "{header}");
        assert!(header.contains("63"), "{header}");
        assert!(!header.contains("MySQL"), "{header}");
    }
}
