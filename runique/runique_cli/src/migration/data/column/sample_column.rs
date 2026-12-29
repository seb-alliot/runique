//! A column for the tests.

#[cfg(test)]
pub(crate) fn sample_column(name: &str) -> crate::migration::types::ParsedColumn {
    crate::migration::types::ParsedColumn {
        name: name.into(),
        ..Default::default()
    }
}
