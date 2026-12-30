//! Per-backend SQL fragments that sea-query does not translate on its own.
use sea_orm::{ColumnTrait, DbBackend, EntityTrait};
use sea_query::{Alias, Condition, Expr, ExprTrait, Func, LikeExpr};

use crate::aliases::ADb;

/// Cast target type for comparing/reading a column as text, valid on the real
/// backend behind `db`.
///
/// `sea_query::Expr::cast_as`/`Expr::cust` take an arbitrary type-name string and
/// emit it verbatim. Unlike `ColumnType::Enum`, which sea-query's own per-backend
/// renderer does translate automatically, a raw `CAST(x AS ...)` target name is
/// never dialect-aware. MySQL reject `TEXT` as a `CAST` target (`CAST(x AS
/// CHAR)` is the equivalent there); PostgreSQL and SQLite both accept `TEXT`.
/// `db.get_database_backend()` is sea-orm's own detection; this function only
/// supplies the one mapping sea-orm has no way to know on its own.
pub fn text_cast_type(db: &ADb) -> &'static str {
    text_cast_type_of(db.get_database_backend())
}

/// Same as [`text_cast_type`], from the backend alone, for code generic over
/// any `ConnectionTrait`.
pub fn text_cast_type_of(backend: sea_orm::DbBackend) -> &'static str {
    match backend {
        sea_orm::DbBackend::MySql => "CHAR",
        _ => "TEXT",
    }
}
/// Not `\`: MySQL treats it as an escape inside string literals too.
const LIKE_ESCAPE: char = '!';

/// `%` and `_` typed by the user are matched literally, not as wildcards.
fn escape_like(term: &str) -> String {
    let mut out = String::with_capacity(term.len());
    for c in term.chars() {
        if matches!(c, '%' | '_' | LIKE_ESCAPE) {
            out.push(LIKE_ESCAPE);
        }
        out.push(c);
    }
    out
}
/// The rows before page `page` (from 1) of `size` rows. The databases take a
/// signed 64-bit offset: a huge page from the URL stays in range, and shows
/// an empty page instead of failing the query.
#[cfg(feature = "admin")]
pub(crate) fn page_offset(page: u64, size: u64) -> u64 {
    std::cmp::min(
        page.saturating_sub(1).saturating_mul(size),
        i64::MAX.unsigned_abs(),
    )
}

/// Case-insensitive search for `term` in any of `cols`. `None` when there is
/// nothing to search (no column, or a blank term): the caller then applies no
/// condition at all.
pub fn search_condition<E: EntityTrait>(
    backend: DbBackend,
    cols: &[E::Column],
    term: &str,
) -> Option<Condition> {
    let term = term.trim();
    if cols.is_empty() || term.is_empty() {
        return None;
    }
    let pattern = format!("%{}%", escape_like(&term.to_lowercase()));
    let cast = Alias::new(text_cast_type_of(backend));
    Some(cols.iter().fold(Condition::any(), |cond, col| {
        cond.add(
            Expr::expr(Func::lower(
                Expr::col((E::default(), *col)).cast_as(cast.clone()),
            ))
            .like(LikeExpr::new(pattern.clone()).escape(LIKE_ESCAPE)),
        )
    }))
}

/// `col` (cast to text for the real backend) compared equal to `val`: the
/// common pattern behind every builtin resource's column filter/scope check.
pub fn text_eq(db: &ADb, col: &str, val: &str) -> Expr {
    Expr::col(Alias::new(col))
        .cast_as(Alias::new(text_cast_type(db)))
        .eq(val)
}

/// Case-insensitive equality (`LOWER(col) = LOWER(val)`), both sides lowered
/// by the database itself so the folding rules always match. SQLite's `LOWER`
/// only folds ASCII: `Œufs` and `œufs` stay distinct there.
pub fn text_eq_ci(db: &ADb, col: &str, val: &str) -> Expr {
    Expr::expr(Func::lower(
        Expr::col(Alias::new(col)).cast_as(Alias::new(text_cast_type(db))),
    ))
    .eq(Func::lower(Expr::val(val)))
}

/// `before`, then `term` with its `%` and `_` matched literally, then `after`:
/// the pattern of `search!`'s `contains`, `startswith`, `endswith`, where the
/// wildcards are the operator's, never the value's.
pub fn like_pattern(before: &str, term: &str, after: &str) -> LikeExpr {
    LikeExpr::new(format!("{before}{}{after}", escape_like(term))).escape(LIKE_ESCAPE)
}

/// `search!`'s `contains` / `startswith` / `endswith`: `col LIKE` the escaped
/// `term` between the operator's own wildcards.
pub fn like_term<C: ColumnTrait>(col: C, before: &str, term: &str, after: &str) -> Expr {
    Expr::col(col.as_column_ref()).like(like_pattern(before, term, after))
}

/// `search!`'s `icontains`: [`like_term`], case-insensitive on every engine.
pub fn ci_like_term<C: ColumnTrait>(col: C, before: &str, term: &str, after: &str) -> Expr {
    Expr::expr(Func::lower(Expr::col(col.as_column_ref()))).like(like_pattern(
        before,
        &term.to_lowercase(),
        after,
    ))
}

/// `search!`'s `iexact`: `LOWER(col) = LOWER(val)`, an equality, so `%` and `_`
/// in the value are plain characters.
pub fn eq_ci<C: ColumnTrait>(col: C, val: &str) -> Expr {
    Expr::expr(Func::lower(Expr::col(col.as_column_ref()))).eq(Func::lower(Expr::val(val)))
}

/// Case-insensitive `LIKE` of `search!`'s `ilike` / `not_ilike`
/// (`not_ilike` when `negate`), the pattern written by the developer, on every engine: sea-query renders `ILIKE` on
/// Postgres only and panics on MySQL and SQLite. `LOWER(col) LIKE`
/// with the pattern lowered here, like `search_cond!`.
pub fn ci_like<C: ColumnTrait>(col: C, pattern: &str, negate: bool) -> Expr {
    let lowered = Expr::expr(Func::lower(Expr::col(col.as_column_ref())));
    let pattern = pattern.to_lowercase();
    if negate {
        lowered.not_like(pattern)
    } else {
        lowered.like(pattern)
    }
}

/// Case-insensitive `LIKE` on `col` (cast to text for the real backend) against
/// `pattern`: the common pattern behind every builtin resource's search.
pub fn ilike(db: &ADb, col: &str, pattern: &str) -> Expr {
    Expr::expr(Func::lower(
        Expr::col(Alias::new(col)).cast_as(Alias::new(text_cast_type(db))),
    ))
    .like(pattern)
}

#[cfg(test)]
#[path = "tests/sql_dialect.rs"]
mod tests;
