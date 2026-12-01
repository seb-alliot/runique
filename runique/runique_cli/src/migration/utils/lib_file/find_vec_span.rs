/// Finds the byte range of the `vec![ ... ]` inside `Migrator::migrations()`,
/// by bracket-depth balance from the first `vec![` — robust whether it's
/// Runique's own multi-line output or a single-line `vec![Box::new(...)]`.
pub(crate) fn find_vec_span(content: &str) -> Option<(usize, usize)> {
    let start = content.find("vec![")?;
    let open = start + "vec![".len() - 1;
    let mut depth = 0i32;
    for (i, ch) in content[open..].char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some((open, open + i + 1));
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // A `]` that doesn't close the list lowers the depth only; an inner `[`
    // raises it. The span ends on the `]` that brings it back to zero.
    #[test]
    fn the_vec_span_ends_at_the_bracket_that_balances_the_first() {
        let content = "x vec![[1, 2], [3]] tail ]";
        let (start, end) = find_vec_span(content).unwrap();
        assert_eq!(&content[start..end], "[[1, 2], [3]]");

        let plain = "vec![a, b] [c]";
        let (start, end) = find_vec_span(plain).unwrap();
        assert_eq!(&plain[start..end], "[a, b]");
    }

    // A list never closed has no span, whatever follows.
    #[test]
    fn an_unclosed_vec_has_no_span() {
        assert_eq!(find_vec_span("vec![[1], 2"), None);
        assert_eq!(find_vec_span("vec!["), None);
        assert_eq!(find_vec_span("no list here"), None);
    }
}
