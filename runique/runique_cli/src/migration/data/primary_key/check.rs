use anyhow::Result;
#[cfg(test)]
use runique_i18n::tf;

#[cfg(test)]
use crate::utils::About;
use crate::utils::Refusal;

/// Refuses a run in which the primary key of a table changed: `changed`
/// holds one line per such table, as `find` writes it.
pub(crate) fn check(changed: &[String]) -> Result<()> {
    if changed.is_empty() {
        return Ok(());
    }
    // Each line names its table first, as `find` writes it: `  table: …`.
    let refusal = changed.iter().fold(
        Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
            [changed.join("\n")],
        ),
        |refusal, line| {
            refusal.about_table(line.trim_start().split(':').next().unwrap_or_default())
        },
    );
    Err(refusal.into())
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
        let error = check(&changed).unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
                &["  books: id (integer) -> code (uuid)\n  notes"]
            )
        );
        // One file each in `errors/`: the table every line starts with.
        assert_eq!(
            Refusal::about_of(&error),
            [
                About::Table("books".to_string()),
                About::Table("notes".to_string())
            ]
        );
    }
}
