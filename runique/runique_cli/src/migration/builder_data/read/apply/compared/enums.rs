use crate::migration::{
    builder_data::read::{
        ReadState,
        treat::{enums_of_schemas, previous_enums},
    },
    types::{ParsedEnum, ParsedSchema},
};

/// The enums as the database has them, then as the project declares them:
/// the snapshots give the first, the models and the `extend!{}` blocks the
/// second. An enum is compared once, whatever the number of columns that
/// use it.
pub(crate) fn compared_enums(state: &ReadState) -> (Vec<ParsedEnum>, Vec<ParsedEnum>) {
    let tables_before: Vec<ParsedSchema> = state
        .snapshots
        .iter()
        .chain(&state.extension_snapshots)
        .cloned()
        .collect();
    let declared: Vec<ParsedSchema> = state
        .models
        .iter()
        .chain(&state.extensions)
        .cloned()
        .collect();
    (
        previous_enums(&tables_before, &state.enums),
        enums_of_schemas(&declared),
    )
}
