pub(super) fn has_word(source: &str, word: &str) -> bool {
    source
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|found| found == word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_word_is_found_whole_only() {
        assert!(has_word("pk: id => Pk,", "Pk"));
        assert!(has_word("cour_id: Pk [required]", "Pk"));
        assert!(has_word("Pk", "Pk"));
        assert!(!has_word("pk: id => i32", "Pk"));
        assert!(!has_word("PkType Pkg my_Pk Pk2", "Pk"));
        assert!(!has_word("", "Pk"));
    }
}
