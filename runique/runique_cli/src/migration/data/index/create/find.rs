use crate::migration::{
    data::index::not_in,
    types::{ParsedIndex, ParsedSchema},
};

/// The indexes the model has and the snapshot has not.
pub(crate) fn find(previous: &ParsedSchema, current: &ParsedSchema) -> Vec<ParsedIndex> {
    not_in(&current.indexes, &previous.indexes)
}
