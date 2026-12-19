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
    /// It has no foreign key on this column.
    NoKey(String),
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

    /// Whether SQLite refuses to drop `column` in place: it is unique, it is
    /// the key of the table or it holds a foreign key.
    pub(super) fn holds_in_place(&self, column: &str) -> bool {
        self.parts.iter().any(|part| {
            column_of(part).is_some_and(|found| found.eq_ignore_ascii_case(column))
                && words(part)
                    .iter()
                    .any(|word| ["UNIQUE", "PRIMARY", "REFERENCES"].contains(&word.as_str()))
        })
    }

    /// This table under the name of `changed`, without `column`.
    pub(super) fn without_column(
        mut self,
        column: &str,
        changed: Self,
    ) -> Result<Self, NotReplaced> {
        let place = self
            .parts
            .iter()
            .position(|part| {
                column_of(part).is_some_and(|found| found.eq_ignore_ascii_case(column))
            })
            .ok_or_else(|| NotReplaced::Missing(column.to_string()))?;
        self.parts.remove(place);
        self.head = changed.head;
        Ok(self)
    }

    /// This table under the name of `changed`, with the foreign key
    /// `changed` gives.
    pub(super) fn with_key(mut self, changed: Self) -> Self {
        self.parts.extend(changed.parts);
        self.head = changed.head;
        self
    }

    /// This table under the name of `changed`, without the foreign key
    /// `changed` gives. sea-query writes no name of a key here: it is told by
    /// its columns, and by the table it points to when several keys start
    /// from them.
    pub(super) fn without_key(mut self, changed: Self) -> Result<Self, NotReplaced> {
        let Some(key) = changed.parts.iter().find_map(|part| key_of(part)) else {
            return Ok(self);
        };
        let same = |names: &[String], others: &[String]| {
            names.len() == others.len()
                && names
                    .iter()
                    .zip(others)
                    .all(|(name, other)| name.eq_ignore_ascii_case(other))
        };
        let from_them: Vec<(usize, Key)> = self
            .parts
            .iter()
            .enumerate()
            .filter_map(|(place, part)| Some((place, key_of(part)?)))
            .filter(|(_, found)| same(&found.columns, &key.columns))
            .collect();
        let place = match from_them.as_slice() {
            [(place, _)] => Some(*place),
            several => several
                .iter()
                .find(|(_, found)| found.target.eq_ignore_ascii_case(&key.target))
                .map(|(place, _)| *place),
        };
        let place = place.ok_or_else(|| NotReplaced::NoKey(key.columns.join(", ")))?;
        self.parts.remove(place);
        self.head = changed.head;
        Ok(self)
    }

    /// This table under the name of `changed`, with each column of `changed`
    /// in the place of its own column of that name.
    pub(super) fn with_columns(mut self, changed: Self) -> Result<Self, NotReplaced> {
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

/// A foreign key written as a constraint of its table.
struct Key {
    columns: Vec<String>,
    target: String,
}

/// The foreign key `part` defines; `None` for a column, whose own
/// `REFERENCES` goes with it, and for another constraint.
fn key_of(part: &str) -> Option<Key> {
    if column_of(part).is_some() {
        return None;
    }
    let (_, columns) = after_word(part, "KEY")?;
    let (opened, closed) = (columns.find('(')?, closing_of(columns)?);
    let (before, target) = after_word(&columns[closed..], "REFERENCES")?;
    before
        .trim_matches([')', ' ', '\n', '\t', '\r'])
        .is_empty()
        .then_some(())?;
    Some(Key {
        columns: names(&columns[opened + 1..closed]),
        target: name_at_start(target.trim_start())?,
    })
}

/// `sql` before and after its first `word` that stands outside its quotes.
fn after_word<'a>(sql: &'a str, word: &str) -> Option<(&'a str, &'a str)> {
    let characters = bare(sql)?;
    let letters: Vec<char> = word.chars().collect();
    let in_a_word = |character: char| character.is_alphanumeric() || character == '_';
    let found = characters.windows(letters.len()).find(|window| {
        let (start, end) = (window[0].0, window[0].0 + word.len());
        window
            .iter()
            .zip(&letters)
            .all(|((_, character), letter)| character.eq_ignore_ascii_case(letter))
            && window[letters.len() - 1].0 == end - 1
            && !sql[..start].ends_with(in_a_word)
            && !sql[end..].starts_with(in_a_word)
    })?;
    let start = found[0].0;
    Some((&sql[..start], &sql[start + word.len()..]))
}

/// Where the first parenthesis of `sql` closes.
fn closing_of(sql: &str) -> Option<usize> {
    bare(sql)?
        .into_iter()
        .find(|(_, character)| *character == ')')
        .map(|(at, _)| at)
}

/// The names of a list, as between the parentheses of a key.
fn names(list: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut start = 0;
    let commas = bare(list).unwrap_or_default();
    let commas = commas.iter().filter(|(_, character)| *character == ',');
    for end in commas.map(|(at, _)| *at).chain([list.len()]) {
        found.extend(name_at_start(list[start..end].trim()));
        start = end + 1;
    }
    found
}

/// The name of the column `part` defines; `None` for a constraint.
fn column_of(part: &str) -> Option<String> {
    let name = name_at_start(part)?;
    let quoted = part.starts_with(['"', '\'', '`', '[']);
    let constraint = CONSTRAINTS.contains(&name.to_ascii_uppercase().as_str());
    (quoted || !constraint).then_some(name)
}

/// The name `sql` starts with, quoted or not.
fn name_at_start(sql: &str) -> Option<String> {
    let first = sql.chars().next()?;
    let closing = match first {
        '"' | '\'' | '`' => first,
        '[' => ']',
        _ => {
            return Some(
                sql.chars()
                    .take_while(|character| !character.is_whitespace() && *character != '(')
                    .collect(),
            );
        }
    };
    let mut name = String::new();
    let mut characters = sql[first.len_utf8()..].chars().peekable();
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
            read(KEPT).with_columns(changed).unwrap().sql(),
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
            read(KEPT).with_columns(changed),
            Err(NotReplaced::Missing("ck".into()))
        );
    }

    const KEYED: &str = r#"CREATE TABLE "t" ( "id" integer PRIMARY KEY, "a_id" integer, "b_id" integer, FOREIGN KEY ("a_id") REFERENCES "a" ("id") ON DELETE CASCADE, CONSTRAINT "both" FOREIGN KEY ("a_id", "b_id") REFERENCES "c" ("x", "y"), FOREIGN KEY ("a_id") REFERENCES "b" ("id") )"#;

    /// A table under its new name that holds one key, from `columns` to
    /// `target`.
    fn one_key(columns: &str, target: &str) -> Definition {
        read(&format!(
            r#"CREATE TABLE "new__t" ( FOREIGN KEY ({columns}) REFERENCES "{target}" ("id") )"#
        ))
    }

    #[test]
    fn a_key_is_told_by_its_columns_then_by_its_target() {
        let left = |columns: &str, target: &str| {
            read(KEYED)
                .without_key(one_key(columns, target))
                .map(|kept| kept.parts[3..].to_vec())
        };
        let parts = read(KEYED).parts;
        assert_eq!(
            left(r#""A_id""#, "b"),
            Ok(vec![parts[3].clone(), parts[4].clone()])
        );
        assert_eq!(
            left(r#""a_id""#, "a"),
            Ok(vec![parts[4].clone(), parts[5].clone()])
        );
        // The only one from these columns, whatever it points to.
        assert_eq!(
            left(r#""a_id", "b_id""#, "renamed"),
            Ok(vec![parts[3].clone(), parts[5].clone()])
        );
        assert_eq!(
            left(r#""b_id""#, "a"),
            Err(NotReplaced::NoKey("b_id".into()))
        );
        assert_eq!(
            left(r#""a_id""#, "elsewhere"),
            Err(NotReplaced::NoKey("a_id".into()))
        );
    }

    #[test]
    fn a_key_added_comes_after_what_the_table_has() {
        let added = read(KEPT).with_key(one_key(r#""size""#, "sizes"));
        assert_eq!(added.head, r#"CREATE TABLE "new__t" "#);
        assert_eq!(added.parts.len(), 7);
        assert_eq!(
            added.parts[6],
            r#"FOREIGN KEY ("size") REFERENCES "sizes" ("id")"#
        );
        assert!(added.sql().ends_with(") STRICT"));
    }

    #[test]
    fn a_column_goes_alone() {
        let changed = || read(r#"CREATE TABLE "new__t" ( "x" integer )"#);
        let left = read(KEPT).without_column("TITLE", changed()).unwrap();
        assert_eq!(left.columns(), ["id", "pr\"ice", "size"]);
        assert_eq!(left.parts.len(), 5);
        assert_eq!(
            read(KEPT).without_column("ck", changed()),
            Err(NotReplaced::Missing("ck".into()))
        );
    }

    #[test]
    fn a_unique_column_and_one_with_a_key_hold_in_place() {
        let kept = read(
            r#"CREATE TABLE "t" ( "id" integer PRIMARY KEY, "slug" text UNIQUE, "a_id" integer REFERENCES "a" ("id"), "note" text DEFAULT 'UNIQUE' )"#,
        );
        for (column, holds) in [
            ("id", true),
            ("Slug", true),
            ("a_id", true),
            ("note", false),
            ("gone", false),
        ] {
            assert_eq!(kept.holds_in_place(column), holds, "{column}");
        }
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
                kept.with_columns(changed),
                Err(NotReplaced::WouldLose("a".into())),
                "{held}"
            );
        }
    }
}
