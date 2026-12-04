use anyhow::Result;

use crate::{
    migration::data::{
        key::create::CreateKey,
        table::{create::CreateTable, rename::RenameTable},
    },
    utils::Refusal,
};

/// `renamed` being the renamed tables in the order their migrations run,
/// before every other table of the run: a key that is new to one of them
/// (`new_keys`) can't wait for its target, its name would be wrong.
/// Pointing to a table this run creates (`created`), or renames later, it
/// is refused.
pub(crate) fn new_key_to_later_table(
    renamed: &[RenameTable],
    created: &[CreateTable],
    new_keys: &[CreateKey],
) -> Result<()> {
    for (place, table) in renamed.iter().enumerate() {
        let waits = |target: &str| {
            created
                .iter()
                .any(|created| created.table.table_name == target)
                || renamed[place + 1..].iter().any(|later| later.to == target)
        };
        if let Some(new) = new_keys
            .iter()
            .find(|new| new.table == table.to && waits(&new.key.to_table))
        {
            return Err(Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::RENAME_WITH_NEW_KEY,
                [&table.to, &new.key.to_table],
            )
            .about_table(&table.to)
            .into());
        }
    }
    Ok(())
}
