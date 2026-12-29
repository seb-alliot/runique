//! `changed_from:` on an enum or a variant: the name it had before.
use std::collections::HashSet;

use runique_i18n::keys::crates::dsl::error;
use syn::{Ident, Result, Token, parse::ParseStream};

use crate::{
    ast::{EnumBackingType, EnumVariant},
    message::say,
    parser::sql_identifier::validate_enum_type_name,
};

/// The optional `[changed_from: "old"]` after a variant.
pub(in crate::parser) fn parse_changed_from(
    content: ParseStream,
    variant: &Ident,
) -> Result<Option<String>> {
    if !content.peek(syn::token::Bracket) {
        return Ok(None);
    }
    let attrs;
    syn::bracketed!(attrs in content);
    // What `migration up` leaves once the directive is applied.
    if attrs.is_empty() {
        return Ok(None);
    }
    let attr: Ident = attrs.parse()?;
    match attr.to_string().as_str() {
        "changed_from" => {}
        "renamed_from" => {
            return Err(syn::Error::new(
                attr.span(),
                say(error::RENAMED_FROM_REPLACED, &[]),
            ));
        }
        other => {
            return Err(syn::Error::new(
                attr.span(),
                say(error::UNKNOWN_ATTRIBUTE, &[&other, variant]),
            ));
        }
    }
    attrs.parse::<Token![:]>()?;
    let old: syn::LitStr = attrs.parse()?;
    let _ = attrs.parse::<Token![,]>();
    if !attrs.is_empty() {
        return Err(attrs.error(say(error::ENUM_CHANGED_FROM_ALONE, &[variant])));
    }
    Ok(Some(old.value()))
}

/// The optional `as "Name"` after the name of an enum.
pub(in crate::parser) fn parse_given_name(input: ParseStream) -> Result<Option<syn::LitStr>> {
    if !input.peek(Token![as]) {
        return Ok(None);
    }
    input.parse::<Token![as]>()?;
    let given: syn::LitStr = input.parse()?;
    validate_enum_type_name(&given)?;
    Ok(Some(given))
}

/// A `changed_from` names a stored value the enum no longer has, once: a
/// value it still has is not taken out, and one value can't become two. An
/// `i8`…`i64` enum stores numbers the migrations don't follow: it takes
/// none.
pub(in crate::parser) fn validate_changed_from(
    name: &Ident,
    backing_type: &EnumBackingType,
    variants: &[EnumVariant],
) -> Result<()> {
    let values: Vec<String> = variants.iter().map(EnumVariant::db_str).collect();
    let mut seen: HashSet<&str> = HashSet::new();
    for variant in variants {
        let Some(old) = &variant.changed_from else {
            continue;
        };
        let v = &variant.name;
        if !matches!(backing_type, EnumBackingType::Auto) {
            return Err(syn::Error::new(
                v.span(),
                say(error::ENUM_CHANGED_FROM_INT, &[name, v]),
            ));
        }
        if values.contains(old) {
            return Err(syn::Error::new(
                v.span(),
                say(error::ENUM_CHANGED_FROM_KEPT, &[v, old, name]),
            ));
        }
        if !seen.insert(old) {
            return Err(syn::Error::new(
                v.span(),
                say(error::ENUM_CHANGED_FROM_TWICE, &[old, name]),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod changed_from_tests {
    use super::*;
    use crate::ast::EnumDef;

    fn parse(src: &str) -> Result<EnumDef> {
        syn::parse_str::<EnumDef>(src)
    }

    fn changed(e: &EnumDef) -> Vec<Option<&str>> {
        e.variants
            .iter()
            .map(|v| v.changed_from.as_deref())
            .collect()
    }

    #[test]
    fn a_variant_says_what_value_its_rows_held_before() {
        for (src, expected) in [
            (
                r#"Genre: [Roman [changed_from: "Poesie"], Policier]"#,
                vec![Some("Poesie"), None],
            ),
            (
                r#"Genre: [Roman = "roman" [changed_from: "poesie"], Policier]"#,
                vec![Some("poesie"), None],
            ),
            (
                r#"Genre: [Roman = ("roman", "Le roman") [changed_from: "poesie"]]"#,
                vec![Some("poesie")],
            ),
            (
                r#"Genre: [Roman: "Le roman" [changed_from: "Poesie",]]"#,
                vec![Some("Poesie")],
            ),
            (r#"Genre: [Roman, Policier]"#, vec![None, None]),
            (r#"Genre: [Roman [], Policier]"#, vec![None, None]),
        ] {
            let e = parse(src).unwrap_or_else(|error| panic!("{src}: {error}"));
            assert_eq!(changed(&e), expected, "{src}");
        }
    }

    #[test]
    fn a_changed_from_that_holds_nothing_is_refused() {
        for src in [
            // Still a value of the enum: nothing is taken out.
            r#"Genre: [Roman [changed_from: "Policier"], Policier]"#,
            r#"Genre: [Roman [changed_from: "polar"], Policier = "polar"]"#,
            // One value can't become two.
            r#"Genre: [Roman [changed_from: "Poesie"], Policier [changed_from: "Poesie"]]"#,
            // Numbers: the migrations don't follow them.
            r#"Genre: i32 [Roman = 1 [changed_from: "Poesie"]]"#,
            // The former word, another attribute, or more than the directive.
            r#"Genre: [Roman [renamed_from: "Poesie"]]"#,
            r#"Genre: [Roman [label: "Poesie"]]"#,
            r#"Genre: [Roman [changed_from: "Poesie", changed_from: "Essai"]]"#,
            r#"Genre: [Roman [changed_from: Poesie]]"#,
        ] {
            assert!(parse(src).is_err(), "accepted: {src}");
        }
    }
}
