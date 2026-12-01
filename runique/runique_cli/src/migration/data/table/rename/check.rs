use anyhow::Result;
use runique_i18n::tf;

/// Refuses two tables that both come from one: `renames` are the renames
/// that hold, as (former table, table), in the order they were declared.
pub(super) fn check(renames: &[(String, String)]) -> Result<()> {
    for (at, (old, new)) in renames.iter().enumerate() {
        if let Some((_, other)) = renames[..at].iter().find(|(o, _)| o == old) {
            anyhow::bail!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::error::RENAMED_TWICE,
                    &[old, other, new]
                )
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rename(old: &str, new: &str) -> (String, String) {
        (old.to_string(), new.to_string())
    }

    #[test]
    fn each_table_coming_from_a_name_of_its_own_is_accepted() {
        check(&[]).unwrap();
        check(&[rename("books", "works"), rename("shelves", "racks")]).unwrap();
    }

    // The message names the former table, the first table that took it, and
    // the one that comes after.
    #[test]
    fn two_tables_from_one_former_name_are_refused_by_their_three_names() {
        let error = check(&[
            rename("books", "works"),
            rename("shelves", "racks"),
            rename("books", "volumes"),
        ])
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::RENAMED_TWICE,
                &["books", "works", "volumes"]
            )
        );
    }
}
