use crate::migration::types::ParsedSchema;

/// Gives `previous`, the snapshot `current` is compared to, the name of
/// `current`, and returns the one it had: another one when the snapshot is
/// the one of the table's former name.
pub(crate) fn former_name(previous: &mut ParsedSchema, current: &ParsedSchema) -> String {
    std::mem::replace(&mut previous.table_name, current.table_name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(name: &str) -> ParsedSchema {
        ParsedSchema {
            table_name: name.into(),
            ..Default::default()
        }
    }

    #[test]
    fn the_snapshot_takes_the_name_of_the_model_and_gives_back_its_own() {
        let mut previous = table("books");
        assert_eq!(former_name(&mut previous, &table("works")), "books");
        assert_eq!(previous.table_name, "works");
        assert_eq!(former_name(&mut previous, &table("works")), "works");
    }
}
