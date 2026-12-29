//! A table for the tests.
#[cfg(test)]
use super::ParsedSchema;

#[cfg(test)]
pub(crate) fn sample_table(name: &str) -> ParsedSchema {
    ParsedSchema {
        table_name: name.into(),
        ..ParsedSchema::default()
    }
}
