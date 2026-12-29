//! Indexes for the tests.

#[cfg(test)]
pub(crate) fn sample_index(name: &str, column: &str) -> crate::migration::types::ParsedIndex {
    sample_index_on(name, &[column], false)
}

#[cfg(test)]
pub(crate) fn sample_index_on(
    name: &str,
    columns: &[&str],
    unique: bool,
) -> crate::migration::types::ParsedIndex {
    crate::migration::types::ParsedIndex {
        name: name.into(),
        columns: columns.iter().map(|c| c.to_string()).collect(),
        unique,
        ..crate::migration::types::ParsedIndex::default()
    }
}
