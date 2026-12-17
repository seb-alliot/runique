/// The characters of `sql` that stand outside its quotes, each with its
/// place. `None` when a quote is left open. A quote doubled inside a text
/// closes it and opens it again, which comes to the same.
pub(super) fn bare(sql: &str) -> Option<Vec<(usize, char)>> {
    let mut found = Vec::new();
    let mut closing: Option<char> = None;
    for (at, character) in sql.char_indices() {
        match (closing, character) {
            (Some(end), _) if character == end => closing = None,
            (Some(_), _) => {}
            (None, '\'' | '"' | '`') => closing = Some(character),
            (None, '[') => closing = Some(']'),
            (None, _) => found.push((at, character)),
        }
    }
    closing.is_none().then_some(found)
}

/// The words of `sql` that stand outside its quotes, in capitals.
pub(super) fn words(sql: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut last: Option<usize> = None;
    for (at, character) in bare(sql).unwrap_or_default() {
        if !(character.is_alphanumeric() || character == '_') {
            last = None;
            continue;
        }
        let capital = character.to_ascii_uppercase();
        match words.last_mut() {
            Some(word) if last == Some(at) => word.push(capital),
            _ => words.push(capital.to_string()),
        }
        last = Some(at + character.len_utf8());
    }
    words
}

/// Whether `sql` is one statement that starts with `start`, and nothing
/// else: no `;`, no comment, every quote and parenthesis closed.
pub(super) fn is_one_statement(sql: &str, start: &str) -> bool {
    let Some(characters) = bare(sql) else {
        return false;
    };
    let comment = characters.windows(2).any(|pair| {
        pair[0].0 + pair[0].1.len_utf8() == pair[1].0
            && matches!((pair[0].1, pair[1].1), ('-', '-') | ('/', '*'))
    });
    let mut depth = 0_i32;
    for (_, character) in &characters {
        match character {
            '(' => depth += 1,
            ')' => depth -= 1,
            ';' | '\0' => return false,
            _ => {}
        }
        if depth < 0 {
            return false;
        }
    }
    sql.starts_with(start) && !comment && depth == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_statement_of_the_kind_asked_for_passes() {
        for sql in [
            r#"CREATE TABLE "t" ( "a" varchar DEFAULT 'x; -- (y''z' )"#,
            r#"CREATE TABLE "a;b" ( "/*" integer DEFAULT -1 )"#,
            "CREATE TABLE [a;b] ( `c--d` integer )",
        ] {
            assert!(is_one_statement(sql, "CREATE TABLE "), "{sql}");
        }
    }

    #[test]
    fn anything_beside_the_statement_is_refused() {
        for sql in [
            r#"CREATE TABLE "t" ( "a" integer ); DROP TABLE "u""#,
            r#"CREATE TABLE "t" ( "a" integer );"#,
            r#"CREATE TABLE "t" ( "a" integer -- note
)"#,
            r#"CREATE TABLE "t" ( "a" integer /* note */ )"#,
            r#"CREATE TABLE "t" ( "a" varchar DEFAULT 'x )"#,
            r#"CREATE TABLE "t" ( "a" integer"#,
            r#"CREATE TABLE "t" ) ( "#,
            r#"DROP TABLE "t""#,
        ] {
            assert!(!is_one_statement(sql, "CREATE TABLE "), "{sql}");
        }
    }

    #[test]
    fn words_leave_out_what_is_quoted() {
        assert_eq!(
            words(r#""check" varchar(20) DEFAULT 'as' Check("a">0)"#),
            ["VARCHAR", "20", "DEFAULT", "CHECK", "0"]
        );
    }
}
