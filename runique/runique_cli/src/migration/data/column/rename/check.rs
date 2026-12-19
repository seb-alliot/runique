use anyhow::Result;

use super::RenameColumn;
use crate::utils::Refusal;

/// Refuses two columns of a table that both come from one: `renames` are
/// the renames that hold.
pub(crate) fn check(renames: &[RenameColumn]) -> Result<()> {
    for (at, rename) in renames.iter().enumerate() {
        if let Some(other) = renames[..at]
            .iter()
            .find(|taken| taken.table == rename.table && taken.from == rename.from)
        {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::COLUMN_RENAMED_TWICE,
                [&rename.table, &rename.from, &other.to, &rename.to],
            )
            .about_table(&rename.table)
            .into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_columns_of_one_table_can_not_come_from_the_same() {
        let rename = |table: &str, from: &str, to: &str| RenameColumn {
            table: table.into(),
            from: from.into(),
            to: to.into(),
        };
        assert!(check(&[rename("a", "x", "y"), rename("a", "x", "z")]).is_err());
        assert!(check(&[rename("a", "x", "y"), rename("b", "x", "y")]).is_ok());
        assert!(check(&[rename("a", "x", "y"), rename("a", "y", "x")]).is_ok());
    }
}
