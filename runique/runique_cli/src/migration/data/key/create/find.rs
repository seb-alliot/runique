use crate::migration::{
    data::key::not_in,
    types::{ParsedFk, ParsedSchema},
};

/// The keys the model has and the snapshot has not.
pub(crate) fn find(previous: &ParsedSchema, current: &ParsedSchema) -> Vec<ParsedFk> {
    not_in(&current.foreign_keys, &previous.foreign_keys)
}
