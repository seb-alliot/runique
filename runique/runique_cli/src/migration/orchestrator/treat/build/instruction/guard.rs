use super::File;

/// The table name the MySQL check of a key's own index looks for: none in a
/// snapshot, which never carries that check.
pub(super) fn guard(named_for: &str, file: File) -> Option<&str> {
    match file {
        File::Migration => Some(named_for),
        File::Snapshot => None,
    }
}
