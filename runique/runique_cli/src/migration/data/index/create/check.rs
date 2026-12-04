use runique_i18n::{keys::cli::makemigrations::error, tf};

use crate::migration::{types::ParsedIndex, utils::MAX_NAME_LENGTH};

/// The line that refuses `index` when its name is too long for the
/// database: the name, its length and the limit. `None` when the name fits.
pub(crate) fn check(index: &ParsedIndex) -> Option<String> {
    (index.name.len() > MAX_NAME_LENGTH).then(|| {
        tf(
            error::INDEX_NAME_TOO_LONG,
            &[
                index.name.clone(),
                index.name.len().to_string(),
                MAX_NAME_LENGTH.to_string(),
            ],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index::sample_index;

    #[test]
    fn an_index_name_is_refused_from_64_characters_with_its_length() {
        let (short, long) = ("i".repeat(63), "i".repeat(64));

        assert_eq!(check(&sample_index(&short, "city")), None);
        assert_eq!(
            check(&sample_index(&long, "city")),
            Some(tf(error::INDEX_NAME_TOO_LONG, &[long.as_str(), "64", "63"]))
        );
    }
}
