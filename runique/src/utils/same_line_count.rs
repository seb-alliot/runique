/// `replacement` written in place of `matched`, with the newlines it lacks
/// put inside its last closing delimiter (`}}` or `%}`), where Tera ignores
/// whitespace: the lines after it keep their number, so the line a Tera error
/// names is the line of the file on disk. Never a `{# #}`: its `#}` would close
/// a comment the developer wrote around the tag.
///
/// Only for a replacement Runique writes: its delimiters are its own, never
/// `-}}` nor inside a string. Without a delimiter, `replacement` is returned
/// as is.
#[must_use]
pub(crate) fn same_line_count(matched: &str, replacement: String) -> String {
    let missing = matched
        .matches('\n')
        .count()
        .saturating_sub(replacement.matches('\n').count());
    let closing = replacement.rfind("}}").max(replacement.rfind("%}"));
    match closing {
        Some(at) if missing > 0 => {
            let mut padded = replacement;
            padded.insert_str(at, &"\n".repeat(missing));
            padded
        }
        _ => replacement,
    }
}
