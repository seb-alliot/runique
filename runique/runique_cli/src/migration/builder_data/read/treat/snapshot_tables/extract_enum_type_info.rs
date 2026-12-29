use crate::migration::builder_data::read::treat::*;

/// Extracts (enum_name, string_values) from an expression `.enum_type("Name", vec![...])`
pub(in crate::migration::builder_data::read::treat) fn extract_enum_type_info(
    expr: &Expr,
) -> (Option<String>, Vec<String>) {
    let chain = collect_chain(expr);
    for mc in &chain {
        if mc.method != "enum_type" {
            continue;
        }
        // First arg: enum name (string literal)
        let enum_name = mc.args.first().and_then(|a| {
            if let Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = a
            {
                Some(s.value())
            } else {
                None
            }
        });
        // Second arg: vec![...] of strings
        let values = if mc.args.len() >= 2 {
            extract_all_str_args(&mc.args[1])
        } else {
            Vec::new()
        };
        return (enum_name, values);
    }
    (None, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(source: &str) -> (Option<String>, Vec<String>) {
        extract_enum_type_info(&syn::parse_str::<Expr>(source).unwrap())
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_name_and_the_values_of_the_enum_are_read() {
        assert_eq!(
            info(r#"ColumnDef::new(Alias::new("mood")).enum_type("mood", vec!["Happy", "Sad"])"#),
            (Some("mood".into()), strings(&["Happy", "Sad"]))
        );
        assert_eq!(
            info(r#"x.enum_type("kind", vec!["Big".to_string()])"#),
            (Some("kind".into()), strings(&["Big"]))
        );
    }

    // `>= 2`: a call with the name alone has no values, and one with both has.
    #[test]
    fn a_call_with_the_name_alone_has_no_values() {
        assert_eq!(
            info(r#"x.enum_type("mood")"#),
            (Some("mood".into()), Vec::new())
        );
        assert_eq!(info("x.enum_type()"), (None, Vec::new()));
        assert_eq!(
            info(r#"x.enum_type("mood", vec![])"#),
            (Some("mood".into()), Vec::new())
        );
    }

    #[test]
    fn a_name_that_is_not_a_string_is_none() {
        assert_eq!(
            info(r#"x.enum_type(name, vec!["Happy"])"#),
            (None, strings(&["Happy"]))
        );
    }

    // `!=`: the calls that are not `enum_type` are passed over, the first
    // `enum_type` answers.
    #[test]
    fn the_other_calls_of_the_chain_are_passed_over() {
        assert_eq!(
            info(r#"x.string().not_null().enum_type("mood", vec!["Happy"]).unique_key()"#),
            (Some("mood".into()), strings(&["Happy"]))
        );
        assert_eq!(
            info(r#"x.enum_type("first", vec!["A"]).enum_type("second", vec!["B"])"#),
            (Some("first".into()), strings(&["A"]))
        );
    }

    #[test]
    fn without_an_enum_type_call_nothing_is_found() {
        assert_eq!(info(r#"x.string().not_null()"#), (None, Vec::new()));
        assert_eq!(
            info(r#"enum_type("mood", vec!["Happy"])"#),
            (None, Vec::new())
        );
        assert_eq!(
            info(r#"x.enum_types("mood", vec!["Happy"])"#),
            (None, Vec::new())
        );
    }
}
