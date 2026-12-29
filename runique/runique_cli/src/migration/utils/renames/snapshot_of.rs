/// What the snapshots hold of the thing named `name`, among `previous`:
/// under that name, or under the one it had before one of `renamed` (former
/// name, name). `None` for a thing that has no snapshot yet. `name_of`
/// gives the name of a snapshot.
pub(crate) fn snapshot_of<'a, T>(
    name: &str,
    previous: &'a [T],
    renamed: &[(&str, &str)],
    name_of: impl Fn(&T) -> &str,
) -> Option<&'a T> {
    let known_as = renamed
        .iter()
        .find(|(_, now)| *now == name)
        .map_or(name, |(was, _)| was);
    previous.iter().find(|item| name_of(item) == known_as)
}

#[cfg(test)]
mod tests {
    use super::snapshot_of;

    #[test]
    fn a_thing_is_found_under_its_name_or_under_its_former_one() {
        let previous = ["genre", "status"];
        let renamed = [("genre", "category")];
        let of = |name: &str| snapshot_of(name, &previous, &renamed, |known| *known).copied();

        assert_eq!(of("status"), Some("status"));
        // Renamed: its snapshot is the one of its former name.
        assert_eq!(of("category"), Some("genre"));
        assert_eq!(of("mood"), None);
        assert_eq!(
            snapshot_of("genre", &previous, &[], |known| *known),
            Some(&"genre")
        );
    }
}
