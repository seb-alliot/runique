//! The uuids of a column that becomes one, or stops being one. SQLite has
//! no type for them, and sea reads each form by its own type only: `Uuid`
//! for the sixteen bytes it writes in a uuid column, `TextUuid` for a text.
//! Copied as they are, the rows already there could not be read any more.
use sea_orm::{
    ConnectionTrait, DbErr, Value,
    prelude::{TextUuid, Uuid},
};
use sea_orm_migration::{SchemaManager, SchemaManagerConnection};
use sea_query::{Alias, ColumnDef, ColumnType, Expr, ExprTrait, Func, Index, Query};

use super::{definition::Definition, refused::not_uuid};

/// The form the uuids of a column are to take.
#[derive(Clone, Copy)]
pub(super) enum Form {
    Bytes,
    Text,
}

/// The form the new definition `column` asks for; `None` when the column
/// holds no uuid, before or after.
pub(super) fn form_of(column: &ColumnDef, former: &Definition) -> Option<Form> {
    match column.get_column_type()? {
        ColumnType::Uuid => Some(Form::Bytes),
        ColumnType::String(_) | ColumnType::Text | ColumnType::Char(_)
            if former.is_uuid(&column.get_column_name()) =>
        {
            Some(Form::Text)
        }
        _ => None,
    }
}

/// The values of a column that change form, each as it is and as it will be.
pub(super) struct Rewritten {
    column: String,
    values: Vec<(Value, Value)>,
}

impl Rewritten {
    /// Reads them in `table`. A value that is no uuid can't become one: it is
    /// refused, as PostgreSQL does. `NULL` stays what it is.
    pub(super) async fn read(
        db: &SchemaManagerConnection<'_>,
        table: &str,
        column: &str,
        form: Form,
    ) -> Result<Self, DbErr> {
        let rows = db
            .query_all(
                &Query::select()
                    .distinct()
                    .column(Alias::new(column))
                    .expr(Func::cust(Alias::new("typeof")).arg(Expr::col(Alias::new(column))))
                    .from(Alias::new(table))
                    .and_where(Expr::col(Alias::new(column)).is_not_null())
                    .to_owned(),
            )
            .await?;
        let mut values = Vec::new();
        for row in &rows {
            let bytes = row.try_get_by_index::<String>(1)? == "blob";
            match (form, bytes) {
                (Form::Bytes, false) => {
                    let uuid: TextUuid = row
                        .try_get_by_index(0)
                        .map_err(|_| not_uuid(table, column))?;
                    let text: String = row.try_get_by_index(0)?;
                    values.push((text.into(), uuid.0.into()));
                }
                (Form::Bytes, true) => {
                    row.try_get_by_index::<Uuid>(0)
                        .map_err(|_| not_uuid(table, column))?;
                }
                (Form::Text, true) => {
                    let uuid: Uuid = row
                        .try_get_by_index(0)
                        .map_err(|_| not_uuid(table, column))?;
                    values.push((uuid.into(), TextUuid(uuid).into()));
                }
                (Form::Text, false) => {}
            }
        }
        Ok(Self {
            column: column.to_string(),
            values,
        })
    }

    /// Gives them their new form in `table`, the copy. An index, there for
    /// that time only, finds each value without reading the whole table.
    pub(super) async fn write(
        &self,
        manager: &SchemaManager<'_>,
        table: &str,
    ) -> Result<(), DbErr> {
        if self.values.is_empty() {
            return Ok(());
        }
        let index = format!("{table}_{}", self.column);
        manager
            .create_index(
                Index::create()
                    .name(&index)
                    .table(Alias::new(table))
                    .col(Alias::new(&self.column))
                    .to_owned(),
            )
            .await?;
        for (was, is) in &self.values {
            manager
                .get_connection()
                .execute(
                    &Query::update()
                        .table(Alias::new(table))
                        .value(Alias::new(&self.column), is.clone())
                        .and_where(Expr::col(Alias::new(&self.column)).eq(was.clone()))
                        .to_owned(),
                )
                .await?;
        }
        manager
            .drop_index(Index::drop().name(&index).to_owned())
            .await
    }
}
