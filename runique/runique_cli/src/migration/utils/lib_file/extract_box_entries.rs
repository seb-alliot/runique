/// Extracts each `Box::new(...)` entry inside a `vec![...]` span, in order. It
/// works regardless of the original line layout (one entry per line, several
/// per line, or all on a single line).
pub(crate) fn extract_box_entries(vec_content: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut rest = vec_content;
    while let Some(start) = rest.find("Box::new(") {
        let after = &rest[start + "Box::new(".len()..];
        let Some(end) = after.find(')') else { break };
        entries.push(format!("Box::new({})", &after[..end]));
        rest = &after[end + 1..];
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_entry_is_taken_whole_in_order_whatever_the_layout() {
        assert_eq!(
            extract_box_entries("[Box::new(a::Migration), Box::new(b::Migration)]"),
            ["Box::new(a::Migration)", "Box::new(b::Migration)"]
        );
        assert_eq!(
            extract_box_entries("[\n    Box::new(a::Migration),\n    Box::new(b::Migration),\n]"),
            ["Box::new(a::Migration)", "Box::new(b::Migration)"]
        );
    }

    // An entry with nothing in it ends at the parenthesis that follows its
    // opening one: the rest is read from the next character, not the one
    // before.
    #[test]
    fn an_empty_entry_is_taken_and_the_next_one_is_not_lost() {
        assert_eq!(
            extract_box_entries("[Box::new(), Box::new(b::Migration)]"),
            ["Box::new()", "Box::new(b::Migration)"]
        );
    }

    #[test]
    fn what_is_not_an_entry_gives_none() {
        assert!(extract_box_entries("[]").is_empty());
        assert!(extract_box_entries("no entry here").is_empty());
        // An entry never closed is dropped, the ones before it are kept.
        assert_eq!(
            extract_box_entries("[Box::new(a::Migration), Box::new(b::Migration"),
            ["Box::new(a::Migration)"]
        );
    }
}
