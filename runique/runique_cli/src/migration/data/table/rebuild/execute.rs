use sea_orm::{ConnectionTrait, DbBackend, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ColumnDef, Query, SqliteQueryBuilder, Table};

use super::{
    bare::is_one_statement,
    definition::{CREATE_TABLE, Definition},
    refused::{keys_enforced, missing, not_carried, not_replaced},
    run_kept::run_kept,
    stored::{beside, create_table_of, enforces_keys, has_rows, last_key, put_last_key},
    uuids::{Rewritten, form_of},
};
use crate::migration::runtime::engine::backend;

const CREATE_INDEX: [&str; 2] = ["CREATE INDEX ", "CREATE UNIQUE INDEX "];

/// Under SQLite, gives the columns `columns` of the existing table `table`
/// the definition they are given here, by rebuilding the table; nothing on
/// the other engines, which change a column in place. The rows, the other
/// columns, the constraints, the indexes and the last key given stay. The
/// uuids of a column that becomes one, or stops being one, change form.
///
/// Refused before anything changes: a column the table doesn't have, a
/// trigger, what the new definition of a column would lose, a value that is
/// no uuid in a column that becomes one, a kept text
/// that is more than its one statement, and a table with rows while the
/// foreign keys are enforced (`migration up` and `down` switch them off).
pub async fn execute(
    manager: &SchemaManager<'_>,
    table: &str,
    columns: Vec<ColumnDef>,
) -> Result<(), DbErr> {
    let Some(first) = columns.first().map(ColumnDef::get_column_name) else {
        return Ok(());
    };
    if backend(manager) != DbBackend::Sqlite {
        return Ok(());
    }
    let db = manager.get_connection();

    // What the database holds.
    let kept = create_table_of(db, table)
        .await?
        .ok_or_else(|| missing(table, &first))?;
    let beside = beside(db, table).await?;
    let would_delete = enforces_keys(db).await? && has_rows(db, table).await?;

    // The new table: the former one, the changed columns put in their place.
    let temporary = format!("new__{table}");
    let former = Definition::read(&kept).ok_or_else(|| not_carried(table, table))?;
    let mut changed = Table::create();
    changed.table(Alias::new(&temporary));
    let mut uuids = Vec::new();
    for column in columns {
        if let Some(form) = form_of(&column, &former) {
            uuids.push((column.get_column_name(), form));
        }
        changed.col(column);
    }
    let names = former.columns();
    let last = if former.auto_increments() {
        last_key(db, table).await?
    } else {
        None
    };
    let rebuilt = Definition::read(&changed.to_string(SqliteQueryBuilder))
        .ok_or_else(|| not_carried(table, &first))?;
    let rebuilt = former
        .with(rebuilt)
        .map_err(|why| not_replaced(table, why))?;

    // Nothing is written before every check has passed.
    if would_delete {
        return Err(keys_enforced(table));
    }
    for object in &beside {
        if !CREATE_INDEX
            .iter()
            .any(|start| is_one_statement(&object.sql, start))
        {
            return Err(not_carried(table, &object.name));
        }
    }
    let mut rewritten = Vec::new();
    for (column, form) in &uuids {
        rewritten.push(Rewritten::read(db, table, column, *form).await?);
    }

    run_kept(db, table, table, &rebuilt.sql(), &[CREATE_TABLE]).await?;
    let mut copy = Query::insert()
        .into_table(Alias::new(&temporary))
        .columns(names.iter().map(Alias::new))
        .to_owned();
    copy.select_from(
        Query::select()
            .columns(names.iter().map(Alias::new))
            .from(Alias::new(table))
            .to_owned(),
    )
    .map_err(|error| DbErr::Custom(error.to_string()))?;
    db.execute(&copy).await?;
    for uuids in &rewritten {
        uuids.write(manager, &temporary).await?;
    }
    manager
        .drop_table(Table::drop().table(Alias::new(table)).to_owned())
        .await?;
    manager
        .rename_table(
            Table::rename()
                .table(Alias::new(&temporary), Alias::new(table))
                .to_owned(),
        )
        .await?;
    for object in &beside {
        run_kept(db, table, &object.name, &object.sql, &CREATE_INDEX).await?;
    }
    if let Some(key) = last {
        put_last_key(db, table, key).await?;
    }
    Ok(())
}
