//! `enums: { Name [Variant, ...], ... }` entry parsing: one `EnumDef` per
//! `Name: [...]` line.
use std::collections::HashSet;

use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, Result, Token,
    parse::{Parse, ParseStream},
};

use super::{
    changed_from::{parse_changed_from, validate_changed_from},
    variant_values::{validate_int_values, validate_string_aliases},
};
use crate::{
    ast::{EnumBackingType, EnumDef, EnumVariant},
    message::say,
    parser::sql_identifier::optional_as_name,
};

impl Parse for EnumDef {
    fn parse(input: ParseStream) -> Result<Self> {
        // Status: [Active, Inactive] or Status: String [Fix="fix"] or Priority: i32 [Low=1]
        // or Status as "OrderStatus": [Active, Inactive]
        let name: Ident = input.parse()?;
        let given_name = optional_as_name(input, error::INVALID_ENUM_TYPE_NAME)?;
        input.parse::<Token![:]>()?;

        let backing_type = parse_backing_type(input)?;
        // Stored as numbers, an enum has no type of its own to name.
        if let Some(given) = &given_name
            && !matches!(backing_type, EnumBackingType::Auto)
        {
            return Err(syn::Error::new(
                given.span(),
                say(error::ENUM_TYPE_NAME_INT, &[&name]),
            ));
        }

        let content;
        syn::bracketed!(content in input);
        let mut variants = Vec::new();
        let mut seen_variant_names: HashSet<String> = HashSet::new();
        while !content.is_empty() {
            let variant_name: Ident = content.parse()?;
            if !seen_variant_names.insert(variant_name.to_string()) {
                return Err(syn::Error::new(
                    variant_name.span(),
                    say(error::ENUM_VARIANT_DUPLICATE, &[&variant_name, &name]),
                ));
            }
            let (value, label) = parse_value_and_label(&content)?;
            let changed_from = parse_changed_from(&content, &variant_name)?;
            variants.push(EnumVariant {
                name: variant_name,
                value,
                label,
                changed_from,
            });
            let _ = content.parse::<Token![,]>();
        }
        if variants.is_empty() {
            return Err(syn::Error::new(
                name.span(),
                say(error::ENUM_NO_VARIANTS, &[&name]),
            ));
        }
        validate_int_values(&name, &backing_type, &variants)?;
        validate_string_aliases(&name, &backing_type, &variants)?;
        validate_changed_from(&name, &backing_type, &variants)?;
        let _ = input.parse::<Token![,]>();
        Ok(EnumDef {
            name,
            given_name: given_name.map(|given| given.value()),
            backing_type,
            variants,
        })
    }
}

/// The optional `i8`, `i16`, `i32` or `i64` before the variants; without it,
/// the type is the one the engine of `.env` calls for. Another name is left
/// unread, for the bracket expected next to refuse it.
fn parse_backing_type(input: ParseStream) -> Result<EnumBackingType> {
    if !input.peek(Ident) {
        return Ok(EnumBackingType::Auto);
    }
    let written: Ident = input.fork().parse()?;
    let backing_type = match written.to_string().as_str() {
        "String" => {
            return Err(syn::Error::new(
                written.span(),
                say(error::ENUM_STRING_DEPRECATED, &[]),
            ));
        }
        "i8" => EnumBackingType::I8,
        "i16" => EnumBackingType::I16,
        "i32" => EnumBackingType::I32,
        "i64" => EnumBackingType::I64,
        _ => return Ok(EnumBackingType::Auto),
    };
    input.parse::<Ident>()?;
    Ok(backing_type)
}

/// What follows the name of a variant: `: label`, `= value` or
/// `= (value, label)`, each being absent when it is not written.
fn parse_value_and_label(input: ParseStream) -> Result<(Option<syn::Lit>, Option<syn::Lit>)> {
    Ok(if input.peek(Token![:]) {
        input.parse::<Token![:]>()?;
        (None, Some(input.parse::<syn::Lit>()?))
    } else if input.peek(Token![=]) {
        input.parse::<Token![=]>()?;
        if input.peek(syn::token::Paren) {
            let inner;
            syn::parenthesized!(inner in input);
            let db_val: syn::Lit = inner.parse()?;
            inner.parse::<Token![,]>()?;
            let lbl: syn::Lit = inner.parse()?;
            (Some(db_val), Some(lbl))
        } else {
            (Some(input.parse::<syn::Lit>()?), None)
        }
    } else {
        (None, None)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> Result<EnumDef> {
        syn::parse_str::<EnumDef>(src)
    }

    #[test]
    fn simple_variants_no_backing_type() {
        let e = parse("Status: [Active, Inactive]").unwrap();
        assert_eq!(e.name.to_string(), "Status");
        assert!(matches!(e.backing_type, EnumBackingType::Auto));
        assert_eq!(e.variants.len(), 2);
    }

    #[test]
    fn an_enum_may_name_its_type() {
        for (src, expected) in [
            ("OrderStatus: [Open]", "orderstatus"),
            (r#"OrderStatus as "OrderStatus": [Open]"#, "OrderStatus"),
            (r#"Status as "order_status": [Open]"#, "order_status"),
        ] {
            assert_eq!(parse(src).unwrap().type_name(), expected, "{src}");
        }
    }

    #[test]
    fn the_name_of_a_type_is_a_plain_name_of_a_text_enum() {
        for src in [
            r#"Status as "": [Open]"#,
            r#"Status as "order status": [Open]"#,
            r#"Status as "a\"b": [Open]"#,
            r#"Status as "../x": [Open]"#,
            "Status as OrderStatus: [Open]",
            // A number in the column: there is no type to name.
            r#"Status as "OrderStatus": i32 [Open = 1]"#,
        ] {
            assert!(parse(src).is_err(), "accepted: {src}");
        }
    }

    #[test]
    fn explicit_i32_backing_type() {
        let e = parse("Priority: i32 [Low = 1, High = (2, \"Haute\")]").unwrap();
        assert!(matches!(e.backing_type, EnumBackingType::I32));
        let values: Vec<_> = e.variants.iter().map(|v| v.int_value()).collect();
        assert_eq!(values, [Some(1), Some(2)]);
    }

    #[test]
    fn explicit_i64_backing_type() {
        let e = parse("BigEnum: i64 [A = 1, B = 5000000000]").unwrap();
        assert!(matches!(e.backing_type, EnumBackingType::I64));
    }

    #[test]
    fn integer_enum_needs_a_value_per_variant() {
        assert!(parse("Priority: i32 [Low, High]").is_err());
        assert!(parse("Priority: i32 [Low = 1, High]").is_err());
        assert!(parse("Priority: i32 [Low: \"Basse\"]").is_err());
        assert!(parse("Priority: i32 [Low = \"low\"]").is_err());
    }

    #[test]
    fn small_integer_backing_types() {
        let e = parse("Level: i8 [Low = 1, High = 127]").unwrap();
        assert!(matches!(e.backing_type, EnumBackingType::I8));
        let e = parse("Code: i16 [A = -300, B = 300]").unwrap();
        assert!(matches!(e.backing_type, EnumBackingType::I16));
        assert!(parse("Level: i8 [Low = 128]").is_err(), "out of i8 range");
        assert!(parse("Code: i16 [A = 40000]").is_err(), "out of i16 range");
    }

    #[test]
    fn integer_enum_value_must_fit_and_be_unique() {
        assert!(parse("Priority: i32 [Low = 3000000000]").is_err());
        assert!(parse("Priority: i32 [Low = 1, High = 1]").is_err());
    }

    #[test]
    fn deprecated_string_backing_type_rejected() {
        let Err(e) = parse("Status: String [Active]") else {
            panic!("String backing type is refused");
        };
        assert!(e.to_string().contains("deprecated"), "says why: {e}");
    }

    #[test]
    fn duplicate_variant_rejected() {
        assert!(parse("Status: [Active, Active]").is_err());
    }

    #[test]
    fn label_matching_another_variants_value_rejected() {
        let Err(e) = parse(r#"Status: [Admin: "draft", Draft="draft"]"#) else {
            panic!("\"draft\" would read back as Admin");
        };
        assert!(
            e.to_string().contains("'Admin' and 'Draft'"),
            "names both: {e}"
        );
    }

    #[test]
    fn value_matching_another_variants_name_rejected() {
        assert!(parse(r#"Status: [Draft, Published="Draft"]"#).is_err());
    }

    #[test]
    fn shared_label_rejected() {
        assert!(parse(r#"Status: [Draft: "Pending", Review: "Pending"]"#).is_err());
    }

    #[test]
    fn a_variant_may_repeat_its_own_aliases() {
        assert!(parse(r#"Status: [Draft="Draft", Published=("published", "Published")]"#).is_ok());
    }

    #[test]
    fn int_enums_are_not_checked_for_string_aliases() {
        // Their `FromStr` matches the variant name only.
        assert!(parse(r#"Level: i32 [Low=(1, "Same"), High=(2, "Same")]"#).is_ok());
    }

    #[test]
    fn empty_variants_rejected() {
        assert!(parse("Status: []").is_err());
    }

    #[test]
    fn variant_with_explicit_int_value_has_no_separate_label() {
        let e = parse("Status: [Active=1, Inactive=0]").unwrap();
        assert!(e.variants[0].label.is_none());
        assert!(matches!(&e.variants[0].value, Some(syn::Lit::Int(_))));
    }

    #[test]
    fn variant_with_tuple_value_and_label() {
        let e = parse(r#"Status: [Active=("active", "Actif")]"#).unwrap();
        let v = &e.variants[0];
        assert!(matches!(&v.value, Some(syn::Lit::Str(s)) if s.value() == "active"));
        assert!(matches!(&v.label, Some(syn::Lit::Str(s)) if s.value() == "Actif"));
    }

    #[test]
    fn variant_with_colon_label_only() {
        let e = parse(r#"Status: [Active: "Actif"]"#).unwrap();
        let v = &e.variants[0];
        assert!(v.value.is_none());
        assert!(matches!(&v.label, Some(syn::Lit::Str(s)) if s.value() == "Actif"));
    }
}
