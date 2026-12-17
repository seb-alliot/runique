//! The rows of a column that uses an enum, on every engine: PostgreSQL is
//! told the type of the values, the others read them as text.
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, Expr, ExprTrait, Query};

use super::list_table::{OWNER, is_list_table};
use crate::migration::data::enum_type::type_name;

/// Gives the rows of `place` (table, column) that hold `from` the value
/// `to`. In the table of a list field, an owner that has both keeps `to`
/// alone: it has each value once.
pub(super) async fn merge_rows(
    manager: &SchemaManager<'_>,
    name: &str,
    place: (&str, &str),
    from: &str,
    to: &str,
) -> Result<(), DbErr> {
    let db = manager.get_connection();
    let (table, column) = place;
    let value = |value: &str| Expr::val(value).as_enum(Alias::new(type_name(name)));
    let holds = |held: &str| Expr::col(Alias::new(column)).eq(value(held));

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
            .value(Alias::new(column), value(to))
            .and_where(holds(from))
            .to_owned(),
    )
    .await?;
    Ok(())
}
