//! What each variant of the data builder answers.
use super::{super::*, Diff};
use crate::migration::{
    builder_data::read::apply::compared::compared_enums,
    utils::treat::destructive::treat::{DestructiveItem, destructive_items},
};

impl Transmit {
    /// Takes the answers of the data builder on what the read handed back,
    /// for a database that keeps its enums as `storage`.
    pub(in crate::migration::orchestrator) fn answers(&self, storage: EnumStorage) -> Result<Diff> {
        answers_of(&self.state, storage)
    }
}

/// The answers of the data builder on `state`: what the four variants found
/// in the run, `rename` first, the others receiving what it found. Nothing
/// is written. Asked again on a state where a table is set aside
/// (`ReadState::pause`). `storage`: how the database keeps an enum.
pub(in crate::migration::orchestrator) fn answers_of(
    state: &ReadState,
    storage: EnumStorage,
) -> Result<Diff> {
    // Two tables that come from one, or a renamed key or index whose
    // name is too long, stop the run before anything else is compared.
    let renamed = RenameFound::collect(state);
    let rename = renamed.clone().treat().validate()?.apply();
    let create = CreateFound::collect(state, &renamed, storage)
        .treat()
        .validate()?
        .apply();
    // A primary key that changed stops the run here: the validation of
    // `update` refuses it.
    let update = UpdateFound::collect(state, &renamed, storage)
        .treat()
        .validate()?;
    let mut diff = Diff {
        create,
        update: update.apply(),
        delete: DeleteFound::collect(state, &renamed, storage)
            .treat()
            .validate()?
            .apply(),
        rename,
        ..Diff::default()
    };

    // What the run would lose, or may: found on the answers, put in
    // order by the sort.
    diff.destructive = destructive_items(&diff.create, &diff.rename, &diff.update, &diff.delete);
    // A table the database doesn't have yet has no row to fill.
    diff.destructive.retain(|item| {
        !(matches!(item, DestructiveItem::AddRequired { .. })
            && state
                .tables_to_come
                .iter()
                .any(|table| table == item.table()))
    });
    let (_, enums_declared) = compared_enums(state);
    diff.enums_declared = enums_declared
        .into_iter()
        .map(|declared| declared.name)
        .collect();

    Ok(diff)
}
