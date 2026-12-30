use super::{
    definition::{Definition, Tables, leading_name, quoted},
    names::{Followed, Names},
};
use crate::migration::utils::rename_steps;

/// The statements that give the tables `now` the definitions they had
/// `before`, in the order they run. Each one stands alone: one that fails
/// doesn't stop the next.
pub(super) fn steps(before: &Tables, now: &Tables, names: &Names) -> Vec<Step> {
    let mut steps = keys_dropped(before, now, names);
    steps.extend(created_tables_dropped(names));
    steps.extend(names_given_back(names));
    steps.extend(
        before
            .iter()
            .filter(|(name, _)| names.now(name).is_none())
            .map(|(name, definition)| Step::of(definition.creation(name))),
    );
    for (name, wanted) in before {
        if let Some(table) = names.now(name)
            && let Some(found) = definition_of(now, &table.name)
        {
            steps.extend(table_given_back(name, wanted, found, table));
        }
    }
    steps.extend(keys_given_back(before, now, names));
    steps
}

/// A statement, and the one to run when it fails.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Step {
    pub(super) sql: String,
    pub(super) otherwise: Option<String>,
}

impl Step {
    fn of(sql: String) -> Self {
        Self {
            sql,
            otherwise: None,
        }
    }
}

/// The name of a table follows the case of its server.
fn definition_of<'a>(tables: &'a Tables, name: &str) -> Option<&'a Definition> {
    tables.get(name).or_else(|| {
        tables
            .iter()
            .find(|(held, _)| held.eq_ignore_ascii_case(name))
            .map(|(_, definition)| definition)
    })
}

/// The names between the parentheses `text` starts with, and what follows.
fn columns_in_front(text: &str) -> Option<(Vec<String>, &str)> {
    let (inside, after) = text.trim_start().strip_prefix('(')?.split_once(')')?;
    Some((columns_in(inside), after))
}

/// Whether the foreign key `key` of the table `table` is the one it had: the
/// same text says something else once a table or a column has the name of
/// another.
fn is_the_one_before(table: &str, key: &(String, String), before: &Tables, names: &Names) -> bool {
    let same_columns = |followed: &Followed, columns: &[String]| {
        columns
            .iter()
            .all(|column| followed.column_now(column) == Some(column))
    };
    let same_table = |name: &str| {
        names
            .named(name)
            .filter(|followed| followed.before.as_deref() == Some(name))
    };
    let both_ends = || {
        let (_, own) = key.1.split_once(" FOREIGN KEY ")?;
        let (own, target) = columns_in_front(own)?;
        let (target, columns) = leading_name(target.split_once("REFERENCES ")?.1)?;
        let (columns, _) = columns_in_front(columns)?;
        Some(same_columns(same_table(table)?, &own) && same_columns(same_table(&target)?, &columns))
    };
    before
        .get(table)
        .is_some_and(|definition| definition.keys.contains(key))
        && both_ends().unwrap_or(false)
}

/// A foreign key that is not the one before holds the tables and the columns
/// at both of its ends: it goes first.
fn keys_dropped(before: &Tables, now: &Tables, names: &Names) -> Vec<Step> {
    let mut steps = Vec::new();
    for (table, definition) in now {
        for key in &definition.keys {
            if !is_the_one_before(table, key, before, names) {
                steps.push(Step::of(format!(
                    "ALTER TABLE {} DROP FOREIGN KEY {}",
                    quoted(table),
                    quoted(&key.0)
                )));
            }
        }
    }
    steps
}

/// They come back last, once the tables they lead to are there.
fn keys_given_back(before: &Tables, now: &Tables, names: &Names) -> Vec<Step> {
    let mut steps = Vec::new();
    for (table, definition) in before {
        for key in &definition.keys {
            let kept = now.get(table).is_some_and(|found| found.keys.contains(key))
                && is_the_one_before(table, key, before, names);
            if !kept {
                steps.push(Step::of(format!(
                    "ALTER TABLE {} ADD {}",
                    quoted(table),
                    key.1
                )));
            }
        }
    }
    steps
}

fn created_tables_dropped(names: &Names) -> Vec<Step> {
    names
        .0
        .iter()
        .filter(|table| table.before.is_none())
        .map(|table| Step::of(format!("DROP TABLE {}", quoted(&table.name))))
        .collect()
}

/// Every table takes its name back in one statement, which MySQL runs whole.
fn names_given_back(names: &Names) -> Option<Step> {
    let renames: Vec<(String, String)> = names
        .0
        .iter()
        .filter_map(|table| {
            let before = table.before.clone()?;
            (before != table.name).then(|| (table.name.clone(), before))
        })
        .collect();
    if renames.is_empty() {
        return None;
    }
    let mut waiting = 0_usize;
    let renames: Vec<String> = rename_steps(&renames, || {
        waiting = waiting.saturating_add(1);
        format!("runique_waits_{waiting}")
    })
    .iter()
    .map(|(from, to)| format!("{} TO {}", quoted(from), quoted(to)))
    .collect();
    Some(Step::of(format!("RENAME TABLE {}", renames.join(", "))))
}

/// The columns, the indexes and the constraints of the table `name`, which
/// has its name back.
fn table_given_back(
    name: &str,
    wanted: &Definition,
    found: &Definition,
    table: &Followed,
) -> Vec<Step> {
    let alter = |changes: &[String]| format!("ALTER TABLE {} {}", quoted(name), changes.join(", "));
    let gone: Vec<&String> = wanted
        .columns
        .iter()
        .map(|(column, _)| column)
        .filter(|column| table.column_now(column).is_none())
        .collect();
    let on_a_column_gone = |text: &str| gone.iter().any(|column| columns_of(text).contains(column));

    // The indexes as they are, on the names the columns take back.
    let indexes: Vec<(String, String)> = found
        .indexes
        .iter()
        .map(|(index, text)| (index.clone(), with_former_names(text, table)))
        .collect();
    let missing: Vec<&(String, String)> = wanted
        .indexes
        .iter()
        .filter(|index| !indexes.contains(index))
        .collect();
    let (later, at_once): (Vec<_>, Vec<_>) = missing
        .into_iter()
        .partition(|(_, text)| on_a_column_gone(text));

    let mut changes = Vec::new();
    for index in &indexes {
        // One a column left keeps its place until that column is back: a
        // foreign key may rely on it.
        if !wanted.indexes.contains(index) && !later.iter().any(|(held, _)| *held == index.0) {
            changes.push(index_dropped(&index.0));
        }
    }
    for check in &found.checks {
        if !wanted.checks.contains(check) {
            changes.push(format!("DROP CHECK {}", quoted(&check.0)));
        }
    }
    for (now, before) in &table.columns {
        let Some(before) = before else {
            changes.push(format!("DROP COLUMN {}", quoted(now)));
            continue;
        };
        let text = |definition: &Definition, name: &str| {
            definition
                .columns
                .iter()
                .find(|(held, _)| held.eq_ignore_ascii_case(name))
                .map(|(_, text)| text.clone())
        };
        let Some(wanted) = text(wanted, before) else {
            continue;
        };
        if now != before || text(found, now).as_ref() != Some(&wanted) {
            changes.push(format!(
                "CHANGE COLUMN {} {} {wanted}",
                quoted(now),
                quoted(before)
            ));
        }
    }
    changes.extend(at_once.iter().map(|(_, text)| format!("ADD {text}")));

    let mut steps = Vec::new();
    if !changes.is_empty() {
        steps.push(Step::of(alter(&changes)));
    }
    let mut previous: Option<&String> = None;
    for (column, text) in &wanted.columns {
        if gone.contains(&column) {
            let place = match previous {
                Some(previous) => format!("AFTER {}", quoted(previous)),
                None => "FIRST".to_string(),
            };
            let added =
                |text: &str| alter(&[format!("ADD COLUMN {} {text} {place}", quoted(column))]);
            // The rows may have no value it takes: better empty than gone.
            let nullable = text
                .contains(" NOT NULL")
                .then(|| added(&text.replacen(" NOT NULL", " NULL", 1)));
            steps.push(Step {
                sql: added(text),
                otherwise: nullable,
            });
        }
        previous = Some(column);
    }
    for (index, text) in later {
        let mut changes = Vec::new();
        if indexes.iter().any(|(held, _)| held == index)
            && !index_left_without_column(found, index, table)
        {
            changes.push(index_dropped(index));
        }
        changes.push(format!("ADD {text}"));
        steps.push(Step::of(alter(&changes)));
    }
    for (check, text) in &wanted.checks {
        if !found
            .checks
            .iter()
            .any(|held| held.0 == *check && held.1 == *text)
        {
            steps.push(Step::of(alter(&[format!("ADD {text}")])));
        }
    }
    steps
}

/// Whether every column of the index goes with the first statement: MySQL
/// drops the index with them.
fn index_left_without_column(found: &Definition, index: &str, table: &Followed) -> bool {
    found
        .indexes
        .iter()
        .filter(|(held, _)| held == index)
        .all(|(_, text)| {
            columns_of(text).iter().all(|column| {
                table
                    .columns
                    .iter()
                    .any(|(now, before)| now == column && before.is_none())
            })
        })
}

fn index_dropped(name: &str) -> String {
    match name {
        "" => "DROP PRIMARY KEY".to_string(),
        name => format!("DROP INDEX {}", quoted(name)),
    }
}

/// The columns an index is on.
fn columns_of(text: &str) -> Vec<String> {
    columns_in(text.split_once('(').map_or("", |(_, rest)| rest))
}

/// The names between backticks of `text`.
fn columns_in(text: &str) -> Vec<String> {
    let mut columns = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find('`') {
        let Some((name, after)) = leading_name(&rest[at..]) else {
            break;
        };
        columns.push(name);
        rest = after;
    }
    columns
}

/// The text of an index with the names its columns had.
fn with_former_names(text: &str, table: &Followed) -> String {
    let Some((start, mut rest)) = text.split_once('(') else {
        return text.to_string();
    };
    let mut out = format!("{start}(");
    while let Some(at) = rest.find('`') {
        let Some((name, after)) = leading_name(&rest[at..]) else {
            break;
        };
        let former = table
            .columns
            .iter()
            .find(|(now, _)| now.eq_ignore_ascii_case(&name))
            .and_then(|(_, before)| before.clone())
            .unwrap_or(name);
        out.push_str(&rest[..at]);
        out.push_str(&quoted(&former));
        rest = after;
    }
    out.push_str(rest);
    out
}
