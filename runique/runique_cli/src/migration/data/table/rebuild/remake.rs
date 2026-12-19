use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ColumnDef, Query, SqliteQueryBuilder, Table, TableCreateStatement};

use super::{
    bare::is_one_statement,
    change::Change,
    definition::{CREATE_TABLE, Definition},
    refused::{keys_enforced, missing_table, not_carried, not_replaced},
    run_kept::run_kept,
    stored::{beside, create_table_of, enforces_keys, has_rows, last_key, put_last_key},
    uuids::{Rewritten, form_of},
};

const CREATE_INDEX: [&str; 2] = ["CREATE INDEX ", "CREATE UNIQUE INDEX "];

/// Under SQLite, applies `change` to the existing table `table` by rebuilding
/// it. The rows, the other columns, the constraints, the indexes and the last
/// key given stay. The uuids of a column that becomes one, or stops being
/// one, change form.
///
/// Refused before anything changes: a column or a key the table doesn't
/// have, a trigger, what the new definition of a column would lose, a value
/// that is no uuid in a column that becomes one, a kept text that is more
/// than its one statement, and a table with rows while the foreign keys are
/// enforced (`migration up` and `down` switch them off).
pub(crate) async fn remake(
    manager: &SchemaManager<'_>,
    table: &str,
    change: Change,
) -> Result<(), DbErr> {
    let db = manager.get_connection();

    // What the database holds.
    let kept = create_table_of(db, table)
        .await?
        .ok_or_else(|| missing_table(table, &change))?;
    let beside = beside(db, table).await?;
    let would_delete = enforces_keys(db).await? && has_rows(db, table).await?;

    // The new table: the former one, with the change.
    let temporary = format!("new__{table}");
    let former = Definition::read(&kept).ok_or_else(|| not_carried(table, table))?;
    let uuids = match &change {
        Change::Columns(columns) => uuid_columns(columns, &former),
        _ => Vec::new(),
    };
    let last = if former.auto_increments() {
        last_key(db, table).await?
    } else {
        None
    };
    let rebuilt = changed(former, table, &temporary, change)?;
    let names = rebuilt.columns();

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

fn uuid_columns(columns: &[ColumnDef], former: &Definition) -> Vec<(String, super::uuids::Form)> {
    columns
        .iter()
        .filter_map(|column| Some((column.get_column_name(), form_of(column, former)?)))
        .collect()
}

/// `former` under the name `temporary`, with `change`. sea-query writes what
/// the change brings: a column or a key is never put in the text by hand.
fn changed(
    former: Definition,
    table: &str,
    temporary: &str,
    change: Change,
) -> Result<Definition, DbErr> {
    let mut brought = Table::create();
    brought.table(Alias::new(temporary));
    let read = |brought: &TableCreateStatement| {
        Definition::read(&brought.to_string(SqliteQueryBuilder))
            .ok_or_else(|| not_carried(table, table))
    };
    match change {
        Change::Columns(columns) => {
            for column in columns {
                brought.col(column);
            }
            former.with_columns(read(&brought)?)
        }
        Change::WithoutColumn(column) => {
            // Only the name of the table is read: without a column, sea-query
            // writes no `CREATE TABLE` at all.
            brought.col(ColumnDef::new(Alias::new(&column)).integer());
            former.without_column(&column, read(&brought)?)
        }
        Change::WithKey(mut key) => {
            brought.foreign_key(&mut key);
            Ok(former.with_key(read(&brought)?))
        }
        Change::WithoutKey(mut key) => {
            brought.foreign_key(&mut key);
            former.without_key(read(&brought)?)
        }
    }
    .map_err(|why| not_replaced(table, why))
}
