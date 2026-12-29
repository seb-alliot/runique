use crate::migration::builder_data::read::treat::*;

/// Same as [`extract_alias_new_str`], but only matches when `expr` itself is
/// directly the `Alias::new(...)` call; it does not recurse into a receiver
/// or nested arguments.
pub fn extract_alias_new_str_inner(expr: &Expr) -> Option<String> {
    if let Expr::Call(ExprCall { func, args, .. }) = expr {
        let is_alias = if let Expr::Path(p) = func.as_ref() {
            p.path.segments.iter().any(|s| s.ident == "Alias")
        } else {
            false
        };
        if is_alias
            && let Some(Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            })) = args.first()
        {
            return Some(s.value());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inner(source: &str) -> Option<String> {
        extract_alias_new_str_inner(&syn::parse_str::<Expr>(source).unwrap())
    }

    #[test]
    fn an_alias_call_gives_its_first_string() {
        assert_eq!(inner(r#"Alias::new("users")"#), Some("users".into()));
        assert_eq!(
            inner(r#"sea_query::Alias::new("users")"#),
            Some("users".into())
        );
        assert_eq!(
            inner(r#"Alias::new("users", "more")"#),
            Some("users".into())
        );
        assert_eq!(inner(r#"Alias("users")"#), Some("users".into()));
    }

    #[test]
    fn a_call_that_is_not_an_alias_gives_nothing() {
        assert_eq!(inner(r#"Other::new("users")"#), None);
        assert_eq!(inner(r#"alias("users")"#), None);
        assert_eq!(inner(r#"Aliases::new("users")"#), None);
    }

    #[test]
    fn an_alias_call_without_a_string_first_gives_nothing() {
        assert_eq!(inner("Alias::new()"), None);
        assert_eq!(inner("Alias::new(name)"), None);
        assert_eq!(inner("Alias::new(1)"), None);
    }

    #[test]
    fn only_the_expression_itself_is_looked_at() {
        assert_eq!(inner(r#"Alias::new("users").to_string()"#), None);
        assert_eq!(inner(r#"wrap(Alias::new("users"))"#), None);
        assert_eq!(inner(r#""users""#), None);
        assert_eq!(inner(r#"(make())("users")"#), None);
    }
}
