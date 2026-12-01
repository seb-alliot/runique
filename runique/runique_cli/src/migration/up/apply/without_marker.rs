/// `content` without the lines that are `marker`; the rest byte for byte.
pub fn without_marker(content: &str, marker: &str) -> String {
    content
        .split_inclusive('\n')
        .filter(|line| line.trim() != marker)
        .collect()
}
