use anyhow::Result;
#[cfg(test)]
use runique_i18n::tf;

use super::RenameTable;
use crate::utils::Refusal;

/// Refuses two tables that both come from one: `renames` are the renames
/// that hold, in the order they were declared.
pub(crate) fn check(renames: &[RenameTable]) -> Result<()> {
    for (at, rename) in renames.iter().enumerate() {
        if let Some(other) = renames[..at].iter().find(|taken| taken.from == rename.from) {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::RENAMED_TWICE,
                [&rename.from, &other.to, &rename.to],
            )
            .about_table(&other.to)
            .about_table(&rename.to)
            .into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rename(old: &str, new: &str) -> RenameTable {
        RenameTable {
            from: old.to_string(),
            to: new.to_string(),
        }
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
