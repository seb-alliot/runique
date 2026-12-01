use super::has_word;
use std::{fs, path::Path};

/// Whether a `.rs` file of the folder holds the word `Pk`. One in a comment
/// counts too: it costs a question to cargo, never a wrong type. A folder
/// that can't be read answers no: reading the models reports it.
pub(super) fn alias_used(entities: &Path) -> bool {
    let Ok(files) = crate::migration::steps::parser::files::rust_files::rust_files(entities) else {
        return false;
    };
    files
        .into_iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .any(|source| has_word(&source, "Pk"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    // Only the `.rs` files of the folder are looked at.
    #[test]
    fn the_alias_is_looked_for_in_the_entity_files() {
        let dir = TempDir::new();
        assert!(!alias_used(dir.path()), "empty folder");
        assert!(!alias_used(&dir.join("missing")), "no folder");

        fs::write(dir.join("notes.txt"), "pk: id => Pk").unwrap();
        fs::write(dir.join("shop.rs"), "pk: id => i32").unwrap();
        assert!(!alias_used(dir.path()));

        fs::write(dir.join("book.rs"), "pk: id => Pk").unwrap();
        assert!(alias_used(dir.path()));
    }
}
