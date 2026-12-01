use crate::migration::{
    data::key::not_in,
    types::{ParsedFk, ParsedSchema},
};

/// The keys the snapshot has and the model has no more.
pub(crate) fn find(previous: &ParsedSchema, current: &ParsedSchema) -> Vec<ParsedFk> {
    not_in(&previous.foreign_keys, &current.foreign_keys)
}
