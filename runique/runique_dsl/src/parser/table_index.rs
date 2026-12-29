//! An index of `unique_together:` or `indexes:`:
//! `(columns) using contains where (tests) as "name"`.
use proc_macro2::Span;
use runique_i18n::keys::crates::dsl::error;
use syn::{Ident, Lit, LitStr, Result, Token, parse::ParseStream};

use super::sql_identifier::{validate_index_name, validate_search_config};
use crate::{
    ast::{IndexCondition, IndexGroup, IndexMethod, IndexTest, IndexValue},
    message::say,
};

/// A `[(col, col), (col, col), ...]` list, as used by both `unique_together`
/// and `indexes`: same shape, parsed once here instead of twice.
pub(super) fn parse_index_list(input: ParseStream) -> Result<Vec<IndexGroup>> {
    let content;
    syn::bracketed!(content in input);
    let mut groups = Vec::new();
    while !content.is_empty() {
        groups.push(parse_index(&content)?);
        let _ = content.parse::<Token![,]>();
    }
    Ok(groups)
}

/// `using` and `where` come in any order, the name last. Two indexes on the
/// same columns would get the same name if it were built from them, so one
/// that has either must be named.
fn parse_index(input: ParseStream) -> Result<IndexGroup> {
    let tuple;
    let place = syn::parenthesized!(tuple in input).span.join();
    let mut columns = Vec::new();
    while !tuple.is_empty() {
        columns.push(tuple.parse::<Ident>()?);
        let _ = tuple.parse::<Token![,]>();
    }

    let mut condition = Vec::new();
    let mut method = None;
    loop {
        if condition.is_empty() && input.peek(Token![where]) {
            input.parse::<Token![where]>()?;
            condition = parse_condition(input)?;
        } else if method.is_none() && next_word(input).is_some_and(|word| word == "using") {
            input.parse::<Ident>()?;
            method = Some(parse_method(input)?);
        } else {
            break;
        }
    }

    let mut name = None;
    if input.peek(Token![as]) {
        input.parse::<Token![as]>()?;
        let given: LitStr = input.parse()?;
        validate_index_name(&given)?;
        name = Some(given.value());
    }
    if name.is_none() && (method.is_some() || !condition.is_empty()) {
        return Err(syn::Error::new(place, say(error::INDEX_NAME_REQUIRED, &[])));
    }
    Ok(IndexGroup {
        columns,
        condition,
        method,
        name,
    })
}

fn next_word(input: ParseStream) -> Option<Ident> {
    input.fork().parse().ok()
}

/// `(guild_id isnull, event_type ne "Discord")`: every test must pass, as in
/// `search!`.
fn parse_condition(input: ParseStream) -> Result<Vec<IndexCondition>> {
    let content;
    let place = syn::parenthesized!(content in input).span.join();
    let mut tests = Vec::new();
    while !content.is_empty() {
        let field: Ident = content.parse()?;
        let word: Ident = content.parse()?;
        let test = match word.to_string().as_str() {
            "isnull" => IndexTest::IsNull,
            "not_null" => IndexTest::NotNull,
            "eq" => IndexTest::Eq(parse_value(&content)?),
            "ne" => IndexTest::Ne(parse_value(&content)?),
            other => {
                return Err(syn::Error::new(
                    word.span(),
                    say(error::INDEX_TEST_UNKNOWN, &[&other]),
                ));
            }
        };
        tests.push(IndexCondition { field, test });
        if !content.is_empty() {
            content.parse::<Token![,]>()?;
        }
    }
    if tests.is_empty() {
        return Err(syn::Error::new(
            place,
            say(error::INDEX_CONDITION_EMPTY, &[]),
        ));
    }
    Ok(tests)
}

fn parse_value(input: ParseStream) -> Result<IndexValue> {
    let minus = input.parse::<Option<Token![-]>>()?;
    let sign = if minus.is_some() { "-" } else { "" };
    let value: Lit = input.parse()?;
    let refused = |span: Span| syn::Error::new(span, say(error::INDEX_VALUE_KIND, &[]));
    match &value {
        Lit::Int(number) => format!("{sign}{}", number.base10_digits())
            .parse()
            .map(IndexValue::Integer)
            .map_err(|_| refused(number.span())),
        Lit::Float(number) => Ok(IndexValue::Float(format!(
            "{sign}{}",
            number.base10_digits()
        ))),
        Lit::Str(text) if minus.is_none() => Ok(IndexValue::Text(text.value())),
        Lit::Bool(value) if minus.is_none() => Ok(IndexValue::Bool(value.value)),
        other => Err(refused(other.span())),
    }
}

fn parse_method(input: ParseStream) -> Result<IndexMethod> {
    let word: Ident = input.parse()?;
    match word.to_string().as_str() {
        "contains" => Ok(IndexMethod::Contains),
        "icontains" => Ok(IndexMethod::IContains),
        "full_text" => {
            let content;
            syn::parenthesized!(content in input);
            let config: LitStr = content.parse()?;
            validate_search_config(&config)?;
            if !content.is_empty() {
                return Err(content.error(say(error::INDEX_METHOD_UNKNOWN, &[&content])));
            }
            Ok(IndexMethod::FullText(config.value()))
        }
        other => Err(syn::Error::new(
            word.span(),
            say(error::INDEX_METHOD_UNKNOWN, &[&other]),
        )),
    }
}

#[cfg(test)]
mod tests {
    use syn::parse::Parse;

    use super::*;

    struct List(Vec<IndexGroup>);

    impl Parse for List {
        fn parse(input: ParseStream) -> Result<Self> {
            parse_index_list(input).map(List)
        }
    }

    fn one(src: &str) -> Result<IndexGroup> {
        syn::parse_str::<List>(&format!("[{src}]")).map(|mut list| list.0.remove(0))
    }

    fn refused(src: &str) -> String {
        match one(src) {
            Ok(_) => panic!("{src} is accepted"),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_condition_keeps_its_tests_in_order() {
        let index = one(
            r#"(a) where (b isnull, c not_null, d ne "x", e eq -4, f eq 1.5, g eq true) as "i""#,
        )
        .unwrap();
        let tests: Vec<(String, IndexTest)> = index
            .condition
            .into_iter()
            .map(|condition| (condition.field.to_string(), condition.test))
            .collect();
        assert_eq!(
            tests,
            [
                ("b".to_string(), IndexTest::IsNull),
                ("c".into(), IndexTest::NotNull),
                ("d".into(), IndexTest::Ne(IndexValue::Text("x".into()))),
                ("e".into(), IndexTest::Eq(IndexValue::Integer(-4))),
                ("f".into(), IndexTest::Eq(IndexValue::Float("1.5".into()))),
                ("g".into(), IndexTest::Eq(IndexValue::Bool(true))),
            ]
        );
        assert_eq!(index.name.as_deref(), Some("i"));
    }

    #[test]
    fn a_method_is_read_before_or_after_the_condition() {
        for (src, method) in [
            (r#"(a) using contains as "i""#, IndexMethod::Contains),
            (
                r#"(a) using icontains where (b isnull) as "i""#,
                IndexMethod::IContains,
            ),
            (
                r#"(a) where (b isnull) using full_text("simple") as "i""#,
                IndexMethod::FullText("simple".into()),
            ),
        ] {
            let index = one(src).unwrap();
            assert_eq!(index.method, Some(method), "{src}");
            assert_eq!(!index.condition.is_empty(), src.contains("where"), "{src}");
        }
    }

    #[test]
    fn a_condition_or_a_method_needs_a_name() {
        let expected = say(error::INDEX_NAME_REQUIRED, &[]);
        assert_eq!(refused("(a) where (b isnull)"), expected);
        assert_eq!(refused("(a) using contains"), expected);
        assert!(one("(a)").unwrap().name.is_none());
    }

    #[test]
    fn what_is_not_known_is_named() {
        assert_eq!(
            refused(r#"(a) where (b gt 4) as "i""#),
            say(error::INDEX_TEST_UNKNOWN, &[&"gt"])
        );
        assert_eq!(
            refused(r#"(a) using gin as "i""#),
            say(error::INDEX_METHOD_UNKNOWN, &[&"gin"])
        );
        assert_eq!(
            refused(r#"(a) where () as "i""#),
            say(error::INDEX_CONDITION_EMPTY, &[])
        );
        assert_eq!(
            refused(r#"(a) where (b eq 'x') as "i""#),
            say(error::INDEX_VALUE_KIND, &[])
        );
        assert_eq!(
            refused(r#"(a) using full_text("a'b") as "i""#),
            say(error::INVALID_SEARCH_CONFIG, &[&"a'b"])
        );
        assert!(one(r#"(a) where (b isnull) where (c isnull) as "i""#).is_err());
        assert!(one(r#"(a) where (b isnull c isnull) as "i""#).is_err());
    }
}
