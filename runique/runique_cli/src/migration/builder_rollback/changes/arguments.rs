//! What the statements of a generated migration are given.
use syn::{BinOp, Expr, ExprCall, ExprLit, ExprMethodCall, Lit};

use crate::migration::{builder_data::read::treat::extract_alias_new_str_inner, types::EnumPlace};

/// The test a migration tells SQLite from the others with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SqliteTest {
    /// `!= DbBackend::Sqlite`: what follows is for every engine but SQLite.
    Others,
    /// `== DbBackend::Sqlite`: what follows is for SQLite alone.
    Alone,
}

/// The test on SQLite `condition` is; `None` for another condition.
pub(crate) fn sqlite_test(condition: &Expr) -> Option<SqliteTest> {
    let Expr::Binary(test) = condition else {
        return None;
    };
    let on_sqlite = matches!(&*test.right, Expr::Path(engine)
        if engine.path.segments.last().is_some_and(|name| name.ident == "Sqlite"));
    match test.op {
        BinOp::Ne(_) if on_sqlite => Some(SqliteTest::Others),
        BinOp::Eq(_) if on_sqlite => Some(SqliteTest::Alone),
        _ => None,
    }
}

/// The table `.table(Alias::new(..))` names.
pub(crate) fn table_of(chain: &[&ExprMethodCall]) -> Option<String> {
    chain
        .iter()
        .find(|call| call.method == "table")
        .and_then(|call| extract_alias_new_str_inner(call.args.first()?))
}

/// The two names `call` is given, the former one first.
pub(crate) fn two_names(call: &ExprMethodCall) -> Option<(String, String)> {
    let mut names = call.args.iter().map(extract_alias_new_str_inner);
    Some((names.next()??, names.next()??))
}

/// The function `call` names, with what it is given.
pub(crate) fn function_called(call: &ExprCall) -> Option<(String, Vec<&Expr>)> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let name = function.path.segments.last()?.ident.to_string();
    Some((name, call.args.iter().collect()))
}

pub(crate) fn string(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

/// The items of `&[..]`.
pub(crate) fn items(expr: &Expr) -> Option<impl Iterator<Item = &Expr>> {
    let Expr::Reference(list) = expr else {
        return None;
    };
    let Expr::Array(list) = &*list.expr else {
        return None;
    };
    Some(list.elems.iter())
}

/// The places of an enum: `&[("books", "genre"), ..]`.
pub(crate) fn places_of(expr: &Expr) -> Option<Vec<EnumPlace>> {
    items(expr)?
        .map(|place| {
            let Expr::Tuple(place) = place else {
                return None;
            };
            let mut names = place.elems.iter().map(string);
            Some(EnumPlace {
                table: names.next()??,
                column: names.next()??,
            })
        })
        .collect()
}
