use crate::migration::RENAMED_TABLE;

/// The former name of the table a migration renames; `None` when it renames
/// none, or when what follows the marker isn't a plain table name (the name
/// becomes a file path).
pub fn renamed_table(content: &str) -> Option<&str> {
    content
        .lines()
        .find_map(|line| line.trim().strip_prefix(RENAMED_TABLE))
        .map(str::trim)
        .filter(|name| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}
