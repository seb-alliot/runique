/// What a snapshot holds as the renames of the run leave it: an item that
/// is the first side of one of `renamed` is held as its second side, what
/// it is now. What is created and what is deleted are told against the
/// result: what a rename names is neither.
pub(crate) fn brought_in_line<T: Clone + PartialEq>(
    previous: &[T],
    renamed: impl IntoIterator<Item = (T, T)>,
) -> Vec<T> {
    let renamed: Vec<(T, T)> = renamed.into_iter().collect();
    previous
        .iter()
        .map(|item| match renamed.iter().find(|(was, _)| was == item) {
            Some((_, now)) => now.clone(),
            None => item.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::brought_in_line;

    #[test]
    fn a_renamed_item_is_held_as_it_is_now_and_the_others_are_left() {
        let renamed = [("authors", "writers")];
        assert_eq!(
            brought_in_line(&["authors", "editors"], renamed),
            ["writers", "editors"]
        );
        assert_eq!(brought_in_line(&["authors"], []), ["authors"]);
        assert!(brought_in_line(&[], renamed).is_empty());
    }
}
