use crate::migration::steps::generate::FROM_MIGRATION;

/// What a generated migration says it starts from; `None` when it doesn't say
/// (written by hand, or before that line existed).
pub fn started_from(content: &str) -> Option<&str> {
    content
        .lines()
        .find_map(|line| line.trim().strip_prefix(FROM_MIGRATION))
        .map(str::trim)
}
