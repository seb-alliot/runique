//! A yes/no value of `.env`.
/// Reads a yes/no value, whatever its case and surrounding spaces: `true`,
/// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
///
/// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
/// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
#[must_use]
pub fn flag_from(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::flag_from;

    #[test]
    fn the_true_words_read_as_true() {
        for word in ["true", "1", "yes", "on"] {
            assert_eq!(flag_from(word), Some(true), "{word}");
        }
    }

    #[test]
    fn the_false_words_read_as_false() {
        for word in ["false", "0", "no", "off"] {
            assert_eq!(flag_from(word), Some(false), "{word}");
        }
    }

    #[test]
    fn case_and_surrounding_spaces_do_not_matter() {
        assert_eq!(flag_from("True"), Some(true));
        assert_eq!(flag_from("  YES\t"), Some(true));
        assert_eq!(flag_from(" OFF "), Some(false));
        assert_eq!(flag_from("\nFalse"), Some(false));
    }

    #[test]
    fn anything_else_is_not_a_flag() {
        for word in ["", " ", "2", "-1", "y", "n", "enabled", "truee", "on off"] {
            assert_eq!(flag_from(word), None, "{word:?}");
        }
    }
}
