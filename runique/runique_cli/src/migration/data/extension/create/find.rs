use super::CreateExtension;
use crate::migration::types::ParsedSchema;

/// The extensions the model needs and its snapshot didn't.
pub(crate) fn find(previous: &ParsedSchema, current: &ParsedSchema) -> Vec<CreateExtension> {
    current
        .extensions
        .iter()
        .filter(|name| !previous.extensions.contains(name))
        .map(|name| CreateExtension {
            table: current.table_name.clone(),
            name: name.clone(),
        })
        .collect()
}
