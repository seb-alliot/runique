use std::sync::{Arc, Mutex, PoisonError};

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr};

use super::{
    definition::{Tables, quoted, read_tables},
    names::{Followed, Names},
    statement::{self, Read},
    steps::steps,
    told::{Told, rows_not_given_back, with_what_was_undone},
};

/// Runs one migration, `run`, on `db`; when it fails, the tables take back
/// the definitions they had `before` it, and the error says so. Once it
/// succeeded, `before` holds what the next one starts from.
pub(crate) async fn one_migration<R>(
    db: &DatabaseConnection,
    before: &mut Option<Tables>,
    run: R,
) -> Result<(), DbErr>
where
    R: AsyncFnOnce(&DatabaseConnection) -> Result<(), DbErr>,
{
    let known = match before.take() {
        Some(tables) => tables,
        None => read_tables(db, None).await?,
    };

    let ran = Arc::new(Mutex::new(Vec::<String>::new()));
    let mut listened = db.clone();
    let kept = Arc::clone(&ran);
    listened.set_metric_callback(move |info| {
        if !info.failed {
            kept.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(info.statement.sql.clone());
        }
    });
    let done = run(&listened).await;
    let statements = std::mem::take(&mut *ran.lock().unwrap_or_else(PoisonError::into_inner));

    let Err(failure) = done else {
        // Not read, they are before the next migration.
        *before = tables_after(db, known, &statements).await.ok();
        return Ok(());
    };
    let told = undone(db, &known, &statements).await;
    Err(with_what_was_undone(failure, &told))
}

/// The tables once `statements` ran: only those they name are read again.
async fn tables_after(
    db: &DatabaseConnection,
    mut tables: Tables,
    statements: &[String],
) -> Result<Tables, DbErr> {
    let mut names = Names::of(&tables);
    let mut touched: Vec<String> = Vec::new();
    for sql in statements {
        let read = statement::read(sql);
        match read.as_ref().and_then(|read| names.follow(read)).zip(read) {
            None => return read_tables(db, None).await,
            Some(((), read)) => touched.extend(tables_of(&read)),
        }
    }
    let touched = with_those_leading_there(&tables, touched);
    if touched.is_empty() {
        return Ok(tables);
    }
    tables.retain(|name, _| !touched.iter().any(|table| table.eq_ignore_ascii_case(name)));
    tables.extend(read_tables(db, Some(&touched)).await?);
    Ok(tables)
}

fn tables_of(read: &Read) -> Vec<String> {
    match read {
        Read::Nothing | Read::Rows(_) => Vec::new(),
        Read::CreateTable { table, .. } | Read::AlterTable { table, .. } => vec![table.clone()],
        Read::DropTables(tables) => tables.clone(),
        Read::RenameTables(renames) => renames
            .iter()
            .flat_map(|(from, to)| [from.clone(), to.clone()])
            .collect(),
    }
}

/// `touched`, with the tables of `tables` that have a foreign key to one of
/// them: the key follows a table or a column that is renamed.
fn with_those_leading_there(tables: &Tables, mut touched: Vec<String>) -> Vec<String> {
    let there: Vec<String> = touched
        .iter()
        .map(|table| format!("references {} ", quoted(table)).to_lowercase())
        .collect();
    touched.extend(
        tables
            .iter()
            .filter(|(_, definition)| {
                definition.keys.iter().any(|(_, text)| {
                    there
                        .iter()
                        .any(|table| text.to_lowercase().contains(table))
                })
            })
            .map(|(name, _)| name.clone()),
    );
    touched
}

/// What is about the tables `concerned`, by the names they had, and about
/// those the migration created.
fn only(
    concerned: &[String],
    before: &Tables,
    now: Tables,
    names: Names,
) -> (Tables, Tables, Names) {
    let wanted = before
        .iter()
        .filter(|(name, _)| concerned.contains(name))
        .map(|(name, definition)| (name.clone(), definition.clone()))
        .collect();
    let is_concerned = |table: &Followed| {
        table
            .before
            .as_ref()
            .is_none_or(|name| concerned.contains(name))
    };
    let now = now
        .into_iter()
        .filter(|(name, _)| names.named(name).is_some_and(is_concerned))
        .collect();
    (
        wanted,
        now,
        Names(names.0.into_iter().filter(is_concerned).collect()),
    )
}

/// Undoes `statements`, which ran on the tables `before`.
pub(crate) async fn undone(
    db: &DatabaseConnection,
    before: &Tables,
    statements: &[String],
) -> Told {
    let now = match read_tables(db, None).await {
        Ok(now) => now,
        Err(unread) => return Told::NotRead(unread.to_string()),
    };

    let mut names = Names::of(before);
    let mut read = Vec::with_capacity(statements.len());
    let mut touched: Vec<String> = Vec::new();
    for sql in statements {
        let Some(statement) = statement::read(sql) else {
            return Told::NotFollowed(Some(sql.clone()));
        };
        let named = tables_of(&statement);
        touched.extend(
            named
                .iter()
                .filter_map(|name| names.named(name)?.before.clone()),
        );
        if names.follow(&statement).is_none() {
            return Told::NotFollowed(None);
        }
        read.push(statement);
    }
    if !names.are_those_of(&now) {
        return Told::NotFollowed(None);
    }
    let rows = rows_not_given_back(before, &names, &read);
    if now == *before && rows.is_empty() {
        return Told::Nothing;
    }

    // The other tables are not this migration's: they stay as they are.
    let concerned = with_those_leading_there(before, touched);
    let (wanted, now, names) = only(&concerned, before, now, names);

    let mut failed = Vec::new();
    for step in steps(&wanted, &now, &names) {
        if let Err(first) = db.execute_unprepared(&step.sql).await {
            failed.push(first.to_string());
            if let Some(otherwise) = step.otherwise
                && let Err(second) = db.execute_unprepared(&otherwise).await
            {
                failed.push(second.to_string());
            }
        }
    }

    match read_tables(db, None).await {
        Ok(after) => Told::Undone {
            rows,
            different: differences(before, &after),
            failed,
        },
        Err(unread) => Told::NotRead(unread.to_string()),
    }
}

/// The tables of `before` that are not the same in `after`, then those that
/// are only there.
fn differences(before: &Tables, after: &Tables) -> Vec<String> {
    let changed = before.iter().filter(|(name, definition)| {
        after
            .get(*name)
            .is_none_or(|found| found.compared() != definition.compared())
    });
    let new = after.iter().filter(|(name, _)| !before.contains_key(*name));
    changed.chain(new).map(|(name, _)| name.clone()).collect()
}
