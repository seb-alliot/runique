use runique_dsl::ast::{IndexMethod, IndexTest, IndexValue};

use crate::migration::{builder_data::read::treat::*, types::ParsedCondition};

/// The index an `Index::create()` chain defines, as `index::create` writes
/// it.
pub(in crate::migration::builder_data::read::treat) fn extract_seaorm_index(
    expr: &Expr,
) -> Option<ParsedIndex> {
    let chain = collect_chain(expr);
    let mut name: Option<String> = None;
    let mut index = ParsedIndex::default();

    for mc in &chain {
        let arg = mc.args.first();
        match mc.method.to_string().as_str() {
            "name" => {
                if let Some(syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                })) = arg
                {
                    name = Some(s.value());
                }
            }
            "col" => {
                if let Some((method, column)) = arg.and_then(searched_column) {
                    index.method = Some(method);
                    index.columns.push(column);
                } else if let Some(arg) = arg
                    && let Some(col) =
                        extract_alias_new_str_inner(arg).or_else(|| extract_str_from_call(arg))
                {
                    index.columns.push(col);
                }
            }
            "unique" => {
                index.unique = true;
            }
            "and_where" => index.condition.extend(arg.and_then(condition)),
            _ => {}
        }
    }

    index.name = name?;
    Some(index)
}

/// The search a column of an index is written for, and that column.
fn searched_column(expr: &Expr) -> Option<(IndexMethod, String)> {
    let chain = collect_chain(expr);
    let first = &chain.first()?.receiver;
    match chain.last()?.method.to_string().as_str() {
        "with_operator_class" => {
            let method = if calls(first, "lower") {
                IndexMethod::IContains
            } else {
                IndexMethod::Contains
            };
            Some((method, extract_alias_new_str(first)?))
        }
        "arg" if extract_alias_new_str(first)? == "to_tsvector" => {
            let [config, column] = chain.as_slice() else {
                return None;
            };
            let IndexValue::Text(config) = value(config.args.first()?)? else {
                return None;
            };
            let column = extract_alias_new_str(column.args.first()?)?;
            Some((IndexMethod::FullText(config), column))
        }
        _ => None,
    }
}

/// Whether `expr` is a call whose first argument, or the argument of that
/// one, is a call to a function `name`.
fn calls(expr: &Expr, name: &str) -> bool {
    let Expr::Call(ExprCall { func, args, .. }) = expr else {
        return false;
    };
    let is_it = match func.as_ref() {
        Expr::Path(path) => path.path.segments.last().is_some_and(|s| s.ident == name),
        _ => false,
    };
    is_it || args.first().is_some_and(|arg| calls(arg, name))
}

/// `Expr::col(Alias::new("hits")).ne(0i64)`.
fn condition(expr: &Expr) -> Option<ParsedCondition> {
    let Expr::MethodCall(call) = expr else {
        return None;
    };
    let against = || call.args.first().and_then(value);
    let test = match call.method.to_string().as_str() {
        "is_null" => IndexTest::IsNull,
        "is_not_null" => IndexTest::NotNull,
        "eq" => IndexTest::Eq(against()?),
        "ne" => IndexTest::Ne(against()?),
        _ => return None,
    };
    Some(ParsedCondition {
        column: extract_alias_new_str(&call.receiver)?,
        test,
    })
}

fn value(expr: &Expr) -> Option<IndexValue> {
    match expr {
        Expr::Lit(ExprLit { lit, .. }) => match lit {
            Lit::Str(value) => Some(IndexValue::Text(value.value())),
            Lit::Bool(value) => Some(IndexValue::Bool(value.value)),
            Lit::Int(number) if number.suffix() == "f64" => {
                Some(IndexValue::Float(number.base10_digits().to_string()))
            }
            Lit::Int(number) => number.base10_parse().ok().map(IndexValue::Integer),
            Lit::Float(number) => Some(IndexValue::Float(number.base10_digits().to_string())),
            _ => None,
        },
        Expr::Unary(minus) if matches!(minus.op, syn::UnOp::Neg(_)) => {
            let Expr::Lit(ExprLit { lit, .. }) = minus.expr.as_ref() else {
                return None;
            };
            match lit {
                Lit::Int(number) if number.suffix() != "f64" => {
                    format!("-{}", number.base10_digits())
                        .parse()
                        .ok()
                        .map(IndexValue::Integer)
                }
                Lit::Int(number) => Some(IndexValue::Float(format!("-{}", number.base10_digits()))),
                Lit::Float(number) => {
                    Some(IndexValue::Float(format!("-{}", number.base10_digits())))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::index;

    // What is written in a snapshot and read back is the same index: without
    // that, each `makemigrations` would find a change.
    #[test]
    fn an_index_is_read_back_as_it_was_written() {
        let on = |column: &str, test| ParsedCondition {
            column: column.into(),
            test,
        };
        let text = |value: &str| IndexValue::Text(value.into());
        let conditions = [
            vec![],
            vec![on("guildId", IndexTest::IsNull)],
            vec![
                on("a", IndexTest::NotNull),
                on("b", IndexTest::Ne(text("it's \"quoted\" \\ é"))),
                on("c", IndexTest::Eq(IndexValue::Integer(i64::MIN))),
                on("d", IndexTest::Eq(IndexValue::Integer(12))),
                on("e", IndexTest::Ne(IndexValue::Float("1.50".into()))),
                on("f", IndexTest::Ne(IndexValue::Float("-2e3".into()))),
                on("g", IndexTest::Eq(IndexValue::Bool(false))),
            ],
        ];
        let methods = [
            None,
            Some(IndexMethod::Contains),
            Some(IndexMethod::IContains),
            Some(IndexMethod::FullText("simple".into())),
        ];
        for condition in &conditions {
            for method in &methods {
                let written = ParsedIndex {
                    name: "i".into(),
                    columns: vec!["searchText".into(), "title".into()],
                    unique: method.is_none(),
                    condition: condition.clone(),
                    method: method.clone(),
                };
                let source = index::create::write("t", &written);
                let source = source.trim().trim_end_matches(';').trim_end_matches('?');
                let Expr::Await(run) = syn::parse_str::<Expr>(source).unwrap() else {
                    panic!("{source}");
                };
                let Expr::MethodCall(call) = *run.base else {
                    panic!("{source}");
                };
                assert_eq!(
                    extract_seaorm_index(&call.args[0]),
                    Some(written),
                    "{source}"
                );
            }
        }
    }
}
