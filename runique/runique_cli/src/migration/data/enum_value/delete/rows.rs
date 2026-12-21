//! The rows of a column that uses an enum, on every engine: PostgreSQL is
//! told the type of the values, the others read them as text.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Query};

use super::list_table::{OWNER, is_list_table};
use crate::migration::data::enum_type::type_name;

/// The rows whose `column`, of the enum `name`, holds `value`.
pub(in crate::migration::data::enum_value) fn holds(name: &str, column: &str, value: &str) -> Expr {
    Expr::col(Alias::new(column)).eq(of_enum(name, value))
}

pub(super) fn of_enum(name: &str, value: &str) -> Expr {
    Expr::val(value).as_enum(Alias::new(type_name(name)))
}

/// Gives the rows of `place` (table, column) that hold `from` the value
/// `to`. In the table of a list field, an owner that has both keeps `to`
/// alone: it has each value once.
pub(in crate::migration::data::enum_value) async fn merge_rows(
    manager: &SchemaManager<'_>,
    name: &str,
    place: (&str, &str),
    from: &str,
    to: &str,
) -> Result<(), DbErr> {
    let db = manager.get_connection();
    let (table, column) = place;
    let holds = |held: &str| holds(name, column, held);

    if is_list_table(manager, table, column).await? {
        // MySQL refuses to read the table it deletes from, unless the
        // selection is worked out first: that is what `DISTINCT` in a
        // subquery of its own asks for.
        let has_both = Query::select()
            .distinct()
            .column(Alias::new(OWNER))
            .from(Alias::new(table))
            .and_where(holds(to))
            .to_owned();
        db.execute(
            &Query::delete()
                .from_table(Alias::new(table))
                .and_where(holds(from))
                .and_where(
                    Expr::col(Alias::new(OWNER)).in_subquery(
                        Query::select()
                            .column(Alias::new(OWNER))
                            .from_subquery(has_both, Alias::new("has_both"))
                            .to_owned(),
                    ),
                )
                .to_owned(),
        )
        .await?;
    }
    db.execute(
        &Query::update()
            .table(Alias::new(table))
            .value(Alias::new(column), of_enum(name, to))
            .and_where(holds(from))
            .to_owned(),
    )
    .await?;
    Ok(())
}
