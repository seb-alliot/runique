use std::collections::BTreeMap;

use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, DbErr, Statement};
use sea_query::{Alias, Expr, ExprTrait, Query};

/// A table as MySQL describes it, each part with the text that creates it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Definition {
    /// (its name, its text without the name), in the order of the table.
    pub(crate) columns: Vec<(String, String)>,
    /// (its name, its text): the indexes; the primary key has no name.
    pub(super) indexes: Vec<(String, String)>,
    /// The foreign keys, then the other constraints.
    pub(super) keys: Vec<(String, String)>,
    pub(super) checks: Vec<(String, String)>,
    /// What follows the parts: the engine, the character set.
    pub(super) options: String,
}

/// Every table of the database, by its name.
pub(crate) type Tables = BTreeMap<String, Definition>;

/// `name` between backticks.
pub(super) fn quoted(name: &str) -> String {
    format!("`{}`", name.replace('`', "``"))
}

/// The name between backticks `text` starts with, and what follows it.
pub(super) fn leading_name(text: &str) -> Option<(String, &str)> {
    let inside = text.strip_prefix('`')?;
    let mut name = String::new();
    let mut rest = inside;
    loop {
        let (part, after) = rest.split_once('`')?;
        name.push_str(part);
        match after.strip_prefix('`') {
            Some(more) => {
                name.push('`');
                rest = more;
            }
            None => return Some((name, after)),
        }
    }
}

impl Definition {
    /// Reads what `SHOW CREATE TABLE` gives: a line for each part.
    pub(super) fn read(text: &str) -> Self {
        let mut read = Self::default();
        let mut lines = text.lines().skip(1);
        for line in lines.by_ref() {
            if line.starts_with(')') {
                read.options = line.trim_start_matches(')').trim().to_string();
                break;
            }
            let part = line.trim();
            read.part(part.strip_suffix(',').unwrap_or(part));
        }
        for line in lines {
            read.options.push('\n');
            read.options.push_str(line);
        }
        read
    }

    fn part(&mut self, part: &str) {
        if let Some((name, text)) = leading_name(part) {
            self.columns.push((name, text.trim().to_string()));
            return;
        }
        let name = part
            .find('`')
            .and_then(|at| leading_name(&part[at..]))
            .map(|(name, _)| name)
            .unwrap_or_default();
        let named = |name: String| (name, part.to_string());
        if part.starts_with("CONSTRAINT") && part.contains(" FOREIGN KEY ") {
            self.keys.push(named(name));
        } else if part.starts_with("CONSTRAINT") {
            self.checks.push(named(name));
        } else if part.starts_with("PRIMARY KEY") {
            self.indexes.push(named(String::new()));
        } else {
            self.indexes.push(named(name));
        }
    }

    /// The statement that creates the table `name`, without its foreign keys.
    pub(super) fn creation(&self, name: &str) -> String {
        let parts: Vec<String> = self
            .columns
            .iter()
            .map(|(name, text)| format!("{} {text}", quoted(name)))
            .chain(
                self.indexes
                    .iter()
                    .chain(&self.checks)
                    .map(|(_, text)| text.clone()),
            )
            .collect();
        format!(
            "CREATE TABLE {} (\n{}\n) {}",
            quoted(name),
            parts.join(",\n"),
            self.options
        )
    }

    /// The same without what says nothing of the changes made to the table:
    /// the next number of its key.
    pub(super) fn compared(&self) -> Self {
        let options = self
            .options
            .split(' ')
            .filter(|option| !option.starts_with("AUTO_INCREMENT="))
            .collect::<Vec<_>>()
            .join(" ");
        let mut compared = Self {
            options,
            ..self.clone()
        };
        compared.indexes.sort();
        compared.keys.sort();
        compared.checks.sort();
        compared
    }
}

/// Reads the tables of the database: those of `only`, or all of them.
pub(crate) async fn read_tables(
    db: &DatabaseConnection,
    only: Option<&[String]>,
) -> Result<Tables, DbErr> {
    let names = db
        .query_all(
            Query::select()
                .column(Alias::new("TABLE_NAME"))
                .from((Alias::new("information_schema"), Alias::new("TABLES")))
                .and_where(Expr::col(Alias::new("TABLE_SCHEMA")).eq(Expr::cust("DATABASE()")))
                .and_where(Expr::col(Alias::new("TABLE_TYPE")).eq("BASE TABLE")),
        )
        .await?;
    let mut tables = Tables::new();
    for row in names {
        let name: String = row.try_get_by_index(0)?;
        if only.is_some_and(|only| !only.iter().any(|asked| asked.eq_ignore_ascii_case(&name))) {
            continue;
        }
        let shown = db
            .query_one_raw(Statement::from_string(
                DbBackend::MySql,
                format!("SHOW CREATE TABLE {}", quoted(&name)),
            ))
            .await?;
        if let Some(shown) = shown {
            let text: String = shown.try_get_by_index(1)?;
            tables.insert(name, Definition::read(&text));
        }
    }
    Ok(tables)
}
