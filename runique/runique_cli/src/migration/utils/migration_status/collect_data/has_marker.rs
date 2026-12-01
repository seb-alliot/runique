/// Whether `content` holds `marker` on a line of its own, wherever it is.
pub fn has_marker(content: &str, marker: &str) -> bool {
    content.lines().any(|line| line.trim() == marker)
}
