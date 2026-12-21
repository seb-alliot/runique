//! `migration down` 1.5: the rows a `down` leaves without a value, looked
//! for in the database as it is before anything is rolled back. The actions
//! that run before the one that needs a value are read backwards, to find
//! what it names under its present name, or not there yet.
use anyhow::Result;
use runique_dsl::array_literal;
use sea_orm::{ConnectionTrait, DbBackend};
use sea_query::{Alias, Expr, ExprTrait, Func, Query, extension::postgres::PgExpr};

use super::{Action, Undone};
use crate::migration::{
    down::treat::Answer,
    types::{EnumPlace, ParsedColumn},
    utils::has_rows,
};

/// The empty rows of a column to fill, the action `index`.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::migration::down) struct RowsToFill {
    pub(in crate::migration::down) index: usize,
    pub(in crate::migration::down) rows: u64,
    /// The table and the column as the database names them now; `None` when
    /// the column only comes back with the run.
    pub(in crate::migration::down) place: Option<EnumPlace>,
}

/// The columns to fill that have empty rows, in the order they come.
pub(in crate::migration::down) async fn rows_to_fill(
    db: &impl ConnectionTrait,
    undone: &[Undone],
) -> Result<Vec<RowsToFill>> {
    let mut found = Vec::new();
    for (index, step) in undone.iter().enumerate() {
        let Action::ColumnToFill { table, column } = &step.action else {
            continue;
        };
        let (rows, place) = empty_rows(db, &undone[..index], table, &column.name).await?;
        if rows > 0 {
            found.push(RowsToFill { index, rows, place });
        }
    }
    Ok(found)
}

/// How many rows of `column`, in `table`, have no value once `before` ran.
async fn empty_rows(
    db: &impl ConnectionTrait,
    before: &[Undone],
    table: &str,
    column: &str,
) -> Result<(u64, Option<EnumPlace>)> {
    let mut now = EnumPlace {
        table: table.to_string(),
        column: column.to_string(),
    };
    for (index, step) in before.iter().enumerate().rev() {
        match &step.action {
            Action::ColumnAdded { table, column }
                if *table == now.table && column.name == now.column =>
            {
                if !left_empty(column) {
                    return Ok((0, None));
                }
                let Some(table) = present_table(&before[..index], &now.table) else {
                    return Ok((0, None));
                };
                return Ok((count(db, &table, None).await?, None));
            }
            Action::ColumnRequired { table, column }
            | Action::EmptyRowsFilled { table, column, .. }
                if *table == now.table && *column == now.column =>
            {
                return Ok((0, None));
            }
            Action::TableCreated { table } if *table == now.table => return Ok((0, None)),
            action => former_place(action, &mut now),
        }
    }
    let empty = Expr::col(Alias::new(&now.column)).is_null();
    Ok((count(db, &now.table, Some(empty)).await?, Some(now)))
}

/// Whether a row of `place` holds `value`, a value of the enum `name`, once
/// the actions already answered ran: `answers` has one answer for each.
pub(in crate::migration::down) async fn rows_hold(
    db: &impl ConnectionTrait,
    undone: &[Undone],
    answers: &[Answer],
    name: &str,
    value: &str,
    place: &EnumPlace,
) -> Result<bool> {
    let before = &undone[..answers.len()];
    let (mut now, mut name, mut value) = (place.clone(), name.to_string(), value.to_string());
    for (index, step) in before.iter().enumerate().rev() {
        match &step.action {
            Action::TableCreated { table } if *table == now.table => return Ok(false),
            Action::ColumnAdded { table, column }
                if *table == now.table && column.name == now.column =>
            {
                let given = default_text(column).is_some_and(|default| gives(&default, &value));
                let present = present_table(&before[..index], &now.table);
                return match present {
                    Some(table) if given => Ok(count(db, &table, None).await? > 0),
                    _ => Ok(false),
                };
            }
            Action::EmptyRowsFilled {
                table,
                column,
                value: filled,
            } if *table == now.table
                && *column == now.column
                && filled
                    .as_deref()
                    .is_some_and(|filled| gives(filled, &value)) =>
            {
                let (rows, _) = empty_rows(db, &before[..index], table, column).await?;
                if rows > 0 {
                    return Ok(true);
                }
            }
            Action::ColumnToFill { table, column }
                if *table == now.table
                    && column.name == now.column
                    && answers[index].is(&value) =>
            {
                return Ok(true);
            }
            Action::EnumTypeRenamed { from, to } if *to == name => name.clone_from(from),
            Action::EnumValueRenamed {
                name: renamed,
                from,
                to,
                places,
            } if *renamed == name || places.contains(&now) => {
                if *to == value {
                    value.clone_from(from);
                } else if *from == value {
                    return Ok(false);
                }
            }
            Action::EnumValueToRemove {
                name: of,
                value: removed,
                places,
                ..
            } if *of == name || places.contains(&now) => {
                if answers[index].is(&value) {
                    return Ok(true);
                }
                if *removed == value {
                    return Ok(false);
                }
            }
            action => former_place(action, &mut now),
        }
    }
    Ok(has_rows(
        db,
        &now.table,
        hold_text(db.get_database_backend(), &now.column, &value),
    )
    .await?)
}

/// Whether `text`, written to a column, gives it `value`: alone, or among the
/// values of an array.
fn gives(text: &str, value: &str) -> bool {
    text == value
        || array_literal::read(text).is_some_and(|values| values.iter().any(|held| held == value))
}

/// The rows whose `column` reads `value`, or an array with it. PostgreSQL
/// compares no text with another type, nor with an enum that doesn't have the
/// value: in JSON, a text contains itself and an array what it holds.
pub(in crate::migration::down) fn hold_text(engine: DbBackend, column: &str, value: &str) -> Expr {
    let column = Expr::col(Alias::new(column));
    let json = |value: Expr| Expr::from(Func::cust(Alias::new("to_jsonb")).arg(value));
    match engine {
        DbBackend::Postgres => {
            json(column).contains(json(Expr::val(value).cast_as(Alias::new("text"))))
        }
        _ => column.eq(value),
    }
}

/// `now` before `action` ran, when it changed one of its names.
fn former_place(action: &Action, now: &mut EnumPlace) {
    match action {
        Action::TableRenamed { from, to } if *to == now.table => now.table.clone_from(from),
        Action::ColumnRenamed { table, from, to } if *table == now.table && *to == now.column => {
            now.column.clone_from(from);
        }
        _ => {}
    }
}

/// The present name of `table`; `None` when the run creates it.
fn present_table(before: &[Undone], table: &str) -> Option<String> {
    let mut now = table.to_string();
    for step in before.iter().rev() {
        match &step.action {
            Action::TableCreated { table } if *table == now => return None,
            Action::TableRenamed { from, to } if *to == now => now.clone_from(from),
            _ => {}
        }
    }
    Some(now)
}

/// Whether the rows of a table have nothing in `column` once it is added.
fn left_empty(column: &ParsedColumn) -> bool {
    column.nullable && !column.has_default_now && column.default_value.is_none()
}

/// The default of `column`, when it is a text.
fn default_text(column: &ParsedColumn) -> Option<String> {
    match syn::parse_str(column.default_value.as_deref()?).ok()? {
        syn::Lit::Str(value) => Some(value.value()),
        _ => None,
    }
}

async fn count(db: &impl ConnectionTrait, table: &str, condition: Option<Expr>) -> Result<u64> {
    let rows = Query::select()
        .expr(Expr::col(sea_query::Asterisk).count())
        .from(Alias::new(table))
        .and_where_option(condition)
        .to_owned();
    let found: Option<i64> = match db.query_one(&rows).await? {
        Some(row) => row.try_get_by_index(0)?,
        None => None,
    };
    Ok(found.unwrap_or_default() as u64)
}

#[cfg(all(test, feature = "sqlite"))]
pub(super) mod tests;
