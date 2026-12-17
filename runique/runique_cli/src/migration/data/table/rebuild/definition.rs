use super::bare::{bare, is_one_statement, words};

/// What the first word of a constraint of the table can be, when it isn't
/// quoted: anything else names a column.
const CONSTRAINTS: [&str; 5] = ["CONSTRAINT", "PRIMARY", "UNIQUE", "CHECK", "FOREIGN"];

/// What a column can hold that its new definition doesn't give back.
const NOT_GIVEN_BACK: [&str; 6] = [
    "PRIMARY",
    "REFERENCES",
    "CHECK",
    "COLLATE",
    "GENERATED",
    "AS",
];

/// What a `CREATE TABLE` starts with, as SQLite keeps it.
pub(super) const CREATE_TABLE: &str = "CREATE TABLE ";

/// A `CREATE TABLE`, its columns and its constraints apart.
#[derive(Debug, PartialEq)]
pub(super) struct Definition {
    /// Up to the parenthesis.
    head: String,
    parts: Vec<String>,
    /// After the parenthesis: the options of the table.
    tail: String,
}

/// Why a column can't be replaced.
#[derive(Debug, PartialEq)]
pub(super) enum NotReplaced {
    /// The table has no column of this name.
    Missing(String),
    /// It holds something its new definition would lose.
    WouldLose(String),
}

impl Definition {
    /// `None` when `sql` is not one `CREATE TABLE` and nothing else.
    pub(super) fn read(sql: &str) -> Option<Self> {
        if !is_one_statement(sql, CREATE_TABLE) {
            return None;
        }
        let mut depth = 0;
        let mut start = None;
        let mut parts = Vec::new();
        for (at, character) in bare(sql)? {
            match character {
                '(' => {
                    depth += 1;
                    if depth == 1 {
                        start = Some((at, at + 1));
                    }
                }
                ')' => depth -= 1,
                _ => {}
            }
            let Some((opened, from)) = start else {
                continue;
            };
            let closed = character == ')' && depth == 0;
            if closed || (character == ',' && depth == 1) {
                parts.push(sql[from..at].trim().to_string());
                start = Some((opened, at + 1));
            }
            if closed {
                return Some(Self {
                    head: sql[..opened].to_string(),
                    parts,
                    tail: sql[at + 1..].to_string(),
                });
            }
        }
        None
    }

    /// The names of its columns, in order.
    pub(super) fn columns(&self) -> Vec<String> {
        self.parts
            .iter()
            .filter_map(|part| column_of(part))
            .collect()
    }

    /// Whether `column` is a uuid, as sea-query names its type here.
    pub(super) fn is_uuid(&self, column: &str) -> bool {
        self.parts.iter().any(|part| {
            column_of(part).is_some_and(|found| found.eq_ignore_ascii_case(column))
                && words(part).iter().any(|word| word == "UUID_TEXT")
        })
    }

    /// Whether the keys it gives are never given twice.
    pub(super) fn auto_increments(&self) -> bool {
        self.parts
            .iter()
            .any(|part| words(part).iter().any(|word| word == "AUTOINCREMENT"))
    }

    /// This table under the name of `changed`, with each column of `changed`
    /// in the place of its own column of that name.
    pub(super) fn with(mut self, changed: Self) -> Result<Self, NotReplaced> {
        for part in changed.parts {
            let Some(name) = column_of(&part) else {
                continue;
            };
            let former = self.parts.iter_mut().find(|former| {
                // SQLite tells no capital from a small letter in a name.
                column_of(former).is_some_and(|found| found.eq_ignore_ascii_case(&name))
            });
            let Some(former) = former else {
                return Err(NotReplaced::Missing(name));
            };
            if words(former)
                .iter()
                .any(|word| NOT_GIVEN_BACK.contains(&word.as_str()))
            {
                return Err(NotReplaced::WouldLose(name));
            }
            *former = part;
        }
        self.head = changed.head;
        Ok(self)
    }

    pub(super) fn sql(&self) -> String {
        format!("{}( {} ){}", self.head, self.parts.join(", "), self.tail)
    }
}

/// The name of the column `part` defines; `None` for a constraint.
fn column_of(part: &str) -> Option<String> {
    let first = part.chars().next()?;
    let closing = match first {
        '"' | '\'' | '`' => first,
        '[' => ']',
        _ => {
            let name: String = part
                .chars()
                .take_while(|character| !character.is_whitespace() && *character != '(')
                .collect();
            let constraint = CONSTRAINTS.contains(&name.to_ascii_uppercase().as_str());
            return (!constraint).then_some(name);
        }
    };
    let mut name = String::new();
    let mut characters = part[first.len_utf8()..].chars().peekable();
    while let Some(character) = characters.next() {
        if character == closing {
            // Doubled, the quote is part of the name.
            if closing == ']' || characters.peek() != Some(&closing) {
                break;
            }
            characters.next();
        }
        name.push(character);
    }
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEPT: &str = r#"CREATE TABLE "t" ( "id" integer PRIMARY KEY AUTOINCREMENT, "title" varchar(20) DEFAULT 'a, (b''c', "pr""ice" real(10, 2), size integer, CONSTRAINT "ck" CHECK (length("title") < 50), UNIQUE ("title", "size") ) STRICT"#;

    fn read(sql: &str) -> Definition {
        Definition::read(sql).unwrap()
    }

    #[test]
    fn the_columns_are_told_from_the_constraints() {
        let kept = read(KEPT);
        assert_eq!(kept.columns(), ["id", "title", "pr\"ice", "size"]);
        assert_eq!(kept.parts.len(), 6);
        assert!(kept.auto_increments());
        assert!(!read(r#"CREATE TABLE "t" ( "autoincrement" integer )"#).auto_increments());
    }

    #[test]
    fn a_table_read_is_written_back_as_it_was() {
        assert_eq!(read(KEPT).sql(), KEPT);
    }

    #[test]
    fn a_uuid_is_told_by_its_type() {
        let kept = read(
            r#"CREATE TABLE "t" ( "id" uuid_text NOT NULL, "uuid_text" text, "note" text DEFAULT 'uuid_text' )"#,
        );
        assert!(kept.is_uuid("id") && kept.is_uuid("ID"));
        for other in ["uuid_text", "note", "gone"] {
            assert!(!kept.is_uuid(other), "{other}");
        }
    }

    // Only the column that changes and the name of the table do.
    #[test]
    fn a_column_takes_the_place_of_the_one_of_its_name() {
        let changed = read(r#"CREATE TABLE "new__t" ( "Title" text NOT NULL )"#);
        assert_eq!(
            read(KEPT).with(changed).unwrap().sql(),
            KEPT.replace(r#"TABLE "t""#, r#"TABLE "new__t""#).replace(
                r#""title" varchar(20) DEFAULT 'a, (b''c'"#,
                r#""Title" text NOT NULL"#
            )
        );
    }

    #[test]
    fn a_column_the_table_does_not_have_is_told() {
        let changed = read(r#"CREATE TABLE "new__t" ( "ck" text )"#);
        assert_eq!(
            read(KEPT).with(changed),
            Err(NotReplaced::Missing("ck".into()))
        );
    }

    // What a hand-made column holds is never lost in silence.
    #[test]
    fn a_column_that_would_lose_something_is_not_replaced() {
        for held in [
            r#"CHECK ("a" > 0)"#,
            r#"REFERENCES "u" ("id")"#,
            "COLLATE NOCASE",
            "GENERATED ALWAYS AS (1)",
            "AS (1)",
            "PRIMARY KEY",
        ] {
            let kept = read(&format!(r#"CREATE TABLE "t" ( "a" integer {held} )"#));
            let changed = read(r#"CREATE TABLE "new__t" ( "a" text )"#);
            assert_eq!(
                kept.with(changed),
                Err(NotReplaced::WouldLose("a".into())),
                "{held}"
            );
        }
    }
}
