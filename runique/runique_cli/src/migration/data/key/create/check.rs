use runique_i18n::{keys::cli::makemigrations::error, tf};

use crate::migration::{types::ParsedFk, utils::MAX_NAME_LENGTH};

/// The line that refuses the key `key` of `table` when the name it is given
/// is too long for the database: the name, its length, the limit, and the
/// columns to shorten. `None` when the name fits. Runique won't guess a
/// shorter name: it would no longer be told from the model alone.
pub(crate) fn check(table: &str, key: &ParsedFk) -> Option<String> {
    let name = key.name_in(table);
    (name.len() > MAX_NAME_LENGTH).then(|| {
        tf(
            error::KEY_NAME_TOO_LONG,
            &[
                name.clone(),
                name.len().to_string(),
                MAX_NAME_LENGTH.to_string(),
                key.from_columns().join("', '"),
            ],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::sample_key;

    // `{table}_author_id_authors_fkey`: 63 characters pass, 64 don't.
    #[test]
    fn a_key_name_is_refused_from_64_characters_with_its_length() {
        let tail = "_author_id_authors_fkey";
        let at_limit = "t".repeat(63 - tail.len());
        let over = "t".repeat(64 - tail.len());

        assert_eq!(check(&at_limit, &sample_key()), None);
        let name = format!("{over}{tail}");
        assert_eq!(
            check(&over, &sample_key()),
            Some(tf(
                error::KEY_NAME_TOO_LONG,
                &[name.as_str(), "64", "63", "author_id"]
            ))
        );
        // The name the model gives takes the place of the long one.
        let named = ParsedFk {
            name: Some("books_authorId_fkey".into()),
            ..sample_key()
        };
        assert_eq!(check(&over, &named), None);
    }
}
