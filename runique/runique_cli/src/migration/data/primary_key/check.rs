use anyhow::Result;
use runique_i18n::tf;

/// Refuses a run in which the primary key of a table changed: `changed`
/// holds one line per such table, as `find` writes it.
pub(crate) fn check(changed: &[String]) -> Result<()> {
    if changed.is_empty() {
        return Ok(());
    }
    anyhow::bail!(
        "{}",
        tf(
            runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
            &[changed.join("\n")]
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_without_a_changed_key_is_accepted() {
        check(&[]).unwrap();
    }

    #[test]
    fn every_table_whose_key_changed_is_named_one_per_line() {
        let changed = [
            "  books: id (integer) -> code (uuid)".to_string(),
            "  notes".to_string(),
        ];
        assert_eq!(
            check(&changed).unwrap_err().to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
                &["  books: id (integer) -> code (uuid)\n  notes"]
            )
        );
    }
}
