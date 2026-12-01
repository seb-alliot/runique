use crate::migration::{
    data::index::not_in,
    types::{ParsedIndex, ParsedSchema},
};

/// The indexes the snapshot has and the model has no more.
pub(crate) fn find(previous: &ParsedSchema, current: &ParsedSchema) -> Vec<ParsedIndex> {
    not_in(&previous.indexes, &current.indexes)
}
