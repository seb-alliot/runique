use anyhow::Result;

use crate::{migration::types::KeySupport, utils::Refusal};

/// Refuses the first foreign key added to or removed from an existing
/// table, among `tables` (the table of each key), where the engine can't
/// change the keys of a table in place (SQLite: the table would have to be
/// rebuilt, which Runique doesn't do yet). `makemigrations` stops before the
/// file is written; `--force` doesn't lift it.
pub(crate) fn refuse_key_change<'a>(
    tables: impl IntoIterator<Item = &'a str>,
    keys: KeySupport,
) -> Result<()> {
    match (keys, tables.into_iter().next()) {
        (KeySupport::Refused, Some(table)) => Err(Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::SQLITE_KEY_CHANGE,
            [table],
        )
        .about_table(table)
        .into()),
        (KeySupport::Refused, None) | (KeySupport::InPlace, _) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_change_is_refused_where_the_engine_cant_do_it_in_place() {
        assert!(refuse_key_change(["books"], KeySupport::InPlace).is_ok());
        assert!(refuse_key_change([], KeySupport::Refused).is_ok());
        let error = refuse_key_change(["books", "notes"], KeySupport::Refused).unwrap_err();
        assert_eq!(
            error.to_string(),
            runique_i18n::tf(
                runique_i18n::keys::cli::makemigrations::error::SQLITE_KEY_CHANGE,
                &["books"]
            )
        );
        assert_eq!(
            Refusal::about_of(&error),
            [crate::utils::About::Table("books".into())]
        );
    }
}
