//! A statement MySQL ran, read for the names it changes.

/// What a statement does to the tables and to their columns.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Read {
    /// Nothing that changes a table or its rows.
    Nothing,
    /// It writes in the rows of the table.
    Rows(String),
    CreateTable {
        table: String,
        columns: Vec<String>,
    },
    DropTables(Vec<String>),
    /// (former name, name), one after the other.
    RenameTables(Vec<(String, String)>),
    /// A change of a table; without `changes`, it changes no name.
    AlterTable {
        table: String,
        changes: Vec<NameChange>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum NameChange {
    Added(String),
    Dropped(String),
    Renamed(String, String),
    TableRenamed(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    /// A word, or a name between backticks.
    Word(String),
    Quoted(String),
    /// A text or a number.
    Value,
    Sign(char),
}

impl Token {
    fn is(&self, word: &str) -> bool {
        matches!(self, Self::Word(found) if found.eq_ignore_ascii_case(word))
    }
}

/// `None` when the text is not closed as it should.
fn tokens(sql: &str) -> Option<Vec<Token>> {
    let mut found = Vec::new();
    let mut chars = sql.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '`' | '\'' | '"' => {
                let mut text = String::new();
                loop {
                    match chars.next()? {
                        '\\' if c != '`' => {
                            chars.next()?;
                        }
                        end if end == c => {
                            if chars.peek() != Some(&c) {
                                break;
                            }
                            chars.next();
                            text.push(c);
                        }
                        other => text.push(other),
                    }
                }
                found.push(if c == '`' {
                    Token::Quoted(text)
                } else {
                    Token::Value
                });
            }
            c if c.is_whitespace() => {}
            c if c.is_alphanumeric() || c == '_' || c == '$' => {
                let mut word = String::from(c);
                while let Some(next) =
                    chars.next_if(|next| next.is_alphanumeric() || matches!(next, '_' | '$'))
                {
                    word.push(next);
                }
                found.push(if c.is_ascii_digit() {
                    Token::Value
                } else {
                    Token::Word(word)
                });
            }
            // A comment may hold a statement of its own.
            '#' => return None,
            '/' if chars.peek() == Some(&'*') => return None,
            '-' if chars.peek() == Some(&'-') => return None,
            sign => found.push(Token::Sign(sign)),
        }
    }
    if found.last() == Some(&Token::Sign(';')) {
        found.pop();
    }
    (!found.contains(&Token::Sign(';'))).then_some(found)
}

/// The tokens still to read.
struct Reader<'a>(&'a [Token]);

impl Reader<'_> {
    /// Takes `words` when they come next.
    fn takes(&mut self, words: &str) -> bool {
        let words: Vec<&str> = words.split(' ').collect();
        let next = self.0.len() >= words.len()
            && words.iter().zip(self.0).all(|(word, token)| token.is(word));
        if next {
            self.0 = &self.0[words.len()..];
        }
        next
    }

    fn takes_one_of(&mut self, words: &[&str]) -> bool {
        words.iter().any(|word| self.takes(word))
    }

    /// The name that comes next, of a thing of this database.
    fn name(&mut self) -> Option<String> {
        let (Token::Word(name) | Token::Quoted(name)) = self.0.first()? else {
            return None;
        };
        self.0 = &self.0[1..];
        (self.0.first() != Some(&Token::Sign('.'))).then(|| name.clone())
    }

    /// What is left, at its commas; those between parentheses set nothing
    /// apart.
    fn parts(&self) -> Vec<&[Token]> {
        let mut depth = 0_usize;
        self.0
            .split(|token| {
                match token {
                    Token::Sign('(') => depth = depth.saturating_add(1),
                    Token::Sign(')') => depth = depth.saturating_sub(1),
                    _ => {}
                }
                depth == 0 && *token == Token::Sign(',')
            })
            .collect()
    }

    /// What is between the parentheses that come next.
    fn in_parentheses(&self) -> Option<Self> {
        if self.0.first() != Some(&Token::Sign('(')) {
            return None;
        }
        let mut depth = 0_usize;
        for (at, token) in self.0.iter().enumerate() {
            match token {
                Token::Sign('(') => depth = depth.saturating_add(1),
                Token::Sign(')') => depth = depth.saturating_sub(1),
                _ => {}
            }
            if depth == 0 {
                return Some(Self(&self.0[1..at]));
            }
        }
        None
    }
}

/// Reads `sql`; `None` for a statement Runique doesn't know, which may
/// change a name.
pub(super) fn read(sql: &str) -> Option<Read> {
    let tokens = tokens(sql)?;
    let mut next = Reader(&tokens);
    if next.takes_one_of(&["SELECT", "SHOW", "SET"]) {
        return Some(Read::Nothing);
    }
    if next.takes("UPDATE") {
        return next.name().map(Read::Rows);
    }
    if next.takes_one_of(&["INSERT", "REPLACE", "DELETE", "TRUNCATE"]) {
        while next.takes_one_of(&["IGNORE", "INTO", "FROM", "TABLE"]) {}
        return next.name().map(Read::Rows);
    }
    if next.takes("CREATE TABLE") {
        next.takes("IF NOT EXISTS");
        return created_table(next);
    }
    if next.takes("DROP TABLE") {
        next.takes("IF EXISTS");
        let tables = next.parts().into_iter().map(|part| Reader(part).name());
        return tables.collect::<Option<_>>().map(Read::DropTables);
    }
    if next.takes("RENAME TABLE") {
        let renames = next.parts().into_iter().map(|part| {
            let mut part = Reader(part);
            let from = part.name()?;
            part.takes("TO").then(|| part.name())?.map(|to| (from, to))
        });
        return renames.collect::<Option<_>>().map(Read::RenameTables);
    }
    if next.takes("ALTER TABLE") {
        let table = next.name()?;
        let changes = next.parts().into_iter().map(altered);
        return Some(Read::AlterTable {
            table,
            changes: changes
                .collect::<Option<Vec<_>>>()?
                .into_iter()
                .flatten()
                .collect(),
        });
    }
    if next.takes("CREATE") {
        next.takes_one_of(&["UNIQUE", "FULLTEXT", "SPATIAL"]);
        return of_an_index(next);
    }
    if next.takes("DROP") {
        return of_an_index(next);
    }
    None
}

/// `INDEX name … ON table`.
fn of_an_index(mut next: Reader<'_>) -> Option<Read> {
    if !next.takes("INDEX") {
        return None;
    }
    let on = next.0.iter().position(|token| token.is("ON"))?;
    Reader(&next.0[on + 1..])
        .name()
        .map(|table| Read::AlterTable {
            table,
            changes: Vec::new(),
        })
}

/// What starts a part of a table that is no column.
const NO_COLUMN: [&str; 9] = [
    "CONSTRAINT",
    "FOREIGN KEY",
    "PRIMARY KEY",
    "UNIQUE",
    "FULLTEXT",
    "SPATIAL",
    "INDEX",
    "KEY",
    "CHECK",
];

fn created_table(mut next: Reader<'_>) -> Option<Read> {
    let table = next.name()?;
    let mut columns = Vec::new();
    for part in next.in_parentheses()?.parts() {
        let mut part = Reader(part);
        if part.takes("LIKE") {
            return None;
        }
        if !part.takes_one_of(&NO_COLUMN) {
            columns.push(part.name()?);
        }
    }
    Some(Read::CreateTable { table, columns })
}

/// One change of an `ALTER TABLE`: `Some(None)` when it changes no name.
fn altered(part: &[Token]) -> Option<Option<NameChange>> {
    let mut part = Reader(part);
    if part.takes("ADD") {
        if part.takes_one_of(&NO_COLUMN) {
            return Some(None);
        }
        part.takes("COLUMN");
        return part.name().map(|name| Some(NameChange::Added(name)));
    }
    if part.takes("DROP") {
        if part.takes_one_of(&NO_COLUMN) {
            return Some(None);
        }
        part.takes("COLUMN");
        return part.name().map(|name| Some(NameChange::Dropped(name)));
    }
    if part.takes("RENAME COLUMN") {
        let from = part.name()?;
        let to = part.takes("TO").then(|| part.name())??;
        return Some(Some(NameChange::Renamed(from, to)));
    }
    if part.takes_one_of(&["RENAME INDEX", "RENAME KEY", "MODIFY", "ALTER"]) {
        return Some(None);
    }
    if part.takes("RENAME") {
        part.takes_one_of(&["TO", "AS"]);
        return part.name().map(|to| Some(NameChange::TableRenamed(to)));
    }
    if part.takes("CHANGE") {
        part.takes("COLUMN");
        return Some(Some(NameChange::Renamed(part.name()?, part.name()?)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn altered(table: &str, changes: Vec<NameChange>) -> Option<Read> {
        Some(Read::AlterTable {
            table: table.into(),
            changes,
        })
    }

    #[test]
    fn the_names_a_statement_changes_are_read() {
        use NameChange::*;
        let created = |columns: &[&str]| {
            Some(Read::CreateTable {
                table: "books".into(),
                columns: names(columns),
            })
        };
        for (sql, wanted) in [
            (
                "CREATE TABLE IF NOT EXISTS `books` ( `id` int NOT NULL, `price` decimal(8, 2) DEFAULT '1,2', CONSTRAINT `k` FOREIGN KEY (`a`, `b`) REFERENCES `x` (`c`, `d`) )",
                created(&["id", "price"]),
            ),
            ("create table books (id int, unique (id))", created(&["id"])),
            (
                "DROP TABLE IF EXISTS `a`, `b`;",
                Some(Read::DropTables(names(&["a", "b"]))),
            ),
            (
                "RENAME TABLE `a` TO `c`, `b` TO `a`",
                Some(Read::RenameTables(vec![
                    ("a".into(), "c".into()),
                    ("b".into(), "a".into()),
                ])),
            ),
            (
                "ALTER TABLE `t` ADD COLUMN `a` int, ADD b text, DROP COLUMN `c`, RENAME COLUMN `d` TO `e`, CHANGE f g int, RENAME TO `u`",
                altered(
                    "t",
                    vec![
                        Added("a".into()),
                        Added("b".into()),
                        Dropped("c".into()),
                        Renamed("d".into(), "e".into()),
                        Renamed("f".into(), "g".into()),
                        TableRenamed("u".into()),
                    ],
                ),
            ),
            (
                "ALTER TABLE `t` MODIFY COLUMN `a` varchar(255) DEFAULT 'it''s, \\' ok', DROP FOREIGN KEY `k`, ADD CONSTRAINT `k` FOREIGN KEY (`a`) REFERENCES `x` (`c`)",
                altered("t", Vec::new()),
            ),
            (
                "CREATE UNIQUE INDEX `i` ON `t` (`a`)",
                altered("t", Vec::new()),
            ),
            ("DROP INDEX `i` ON `t`", altered("t", Vec::new())),
            ("UPDATE `t` SET `a` = ?", Some(Read::Rows("t".into()))),
            (
                "INSERT INTO `t` (`a`) VALUES (?)",
                Some(Read::Rows("t".into())),
            ),
            ("SELECT `a` FROM `t`", Some(Read::Nothing)),
        ] {
            assert_eq!(read(sql), wanted, "{sql}");
        }
    }

    #[test]
    fn a_statement_that_may_change_something_else_is_not_read() {
        for sql in [
            "CREATE TABLE `a` LIKE `b`",
            "CREATE TABLE `a` (LIKE `b`)",
            "CREATE VIEW `v` AS SELECT 1",
            "CREATE TRIGGER `t` BEFORE INSERT ON `a` FOR EACH ROW SET NEW.a = 1",
            "DROP DATABASE `d`",
            "ALTER TABLE `d`.`t` ADD COLUMN `a` int",
            "ALTER TABLE `t` ENGINE = MyISAM",
            "ALTER TABLE `t` ADD COLUMN (`a` int, `b` int)",
            "SELECT 1; DROP TABLE `a`",
            "/* c */ DROP TABLE `a`",
            "UPDATE `t` SET `a` = 'open",
        ] {
            assert_eq!(read(sql), None, "{sql}");
        }
    }
}
