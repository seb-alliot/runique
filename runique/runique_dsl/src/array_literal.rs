//! The text PostgreSQL reads an array from and gives it back as:
//! `{"a","b c"}`, `{1,2}`.

/// `text` as one value of an array, always in quotes.
pub fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', r"\\").replace('"', r#"\""#))
}

/// The array that holds `values`.
pub fn write<T: AsRef<str>>(values: &[T]) -> String {
    let written: Vec<String> = values.iter().map(|value| quoted(value.as_ref())).collect();
    format!("{{{}}}", written.join(","))
}

/// The values of `array`, with or without quotes. `None` when it is not the
/// text of an array of one dimension, or when it holds a `NULL`.
pub fn read(array: &str) -> Option<Vec<String>> {
    let inside = array.strip_prefix('{')?.strip_suffix('}')?;
    let mut values = Vec::new();
    if inside.is_empty() {
        return Some(values);
    }
    let mut letters = inside.chars().peekable();
    loop {
        let mut value = String::new();
        if letters.next_if_eq(&'"').is_some() {
            loop {
                match letters.next()? {
                    '"' => break,
                    '\\' => value.push(letters.next()?),
                    letter => value.push(letter),
                }
            }
        } else {
            while let Some(letter) = letters.next_if(|letter| *letter != ',') {
                match letter {
                    '"' | '{' | '}' => return None,
                    '\\' => value.push(letters.next()?),
                    letter => value.push(letter),
                }
            }
            if value.is_empty() || value.eq_ignore_ascii_case("null") {
                return None;
            }
        }
        values.push(value);
        match letters.next() {
            None => return Some(values),
            Some(',') => {}
            Some(_) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_array_reads_back_as_it_was_written() {
        for values in [
            vec![],
            vec!["BAN"],
            vec!["a", "b c"],
            vec![r#"a"b"#, r"c\d", "{,}", "", "null", "L'été"],
        ] {
            assert_eq!(read(&write(&values)).unwrap(), values);
        }
    }

    // PostgreSQL leaves out the quotes a value can do without.
    #[test]
    fn an_array_of_postgres_reads_without_its_quotes() {
        assert_eq!(read("{BAN,\"a b\",1}").unwrap(), ["BAN", "a b", "1"]);
    }

    #[test]
    fn what_is_no_array_of_values_is_not_read() {
        for text in [
            "",
            "BAN",
            "{BAN",
            "{BAN,}",
            "{,BAN}",
            "{\"BAN}",
            "{\"BAN\"x}",
            "{{BAN},{KICK}}",
            "{NULL}",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
