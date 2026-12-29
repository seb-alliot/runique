//! What a field drawn from an enum asks of that enum: its `default` is one of
//! its values, and an array holds one stored as text.
use runique_i18n::keys::crates::dsl::error;

use crate::{
    array_literal,
    ast::{EnumBackingType, EnumDef, EnumVariant, FormFieldAttr, FormFieldDecl, FormFieldType},
    message::say,
};

/// The `default` of a field drawn from an enum of the block is one of the
/// values the enum stores, never a value from elsewhere: the rows written
/// with it could not be read. An enum that is not declared in the block is not looked at.
pub(crate) fn validate_enum_defaults(
    enums: &[EnumDef],
    fields: &[FormFieldDecl],
) -> syn::Result<()> {
    for field in fields {
        let enum_ref = field.attrs.iter().find_map(|attr| match attr {
            FormFieldAttr::EnumRef(name) => Some(name),
            _ => None,
        });
        let default = field.attrs.iter().find_map(|attr| match attr {
            FormFieldAttr::Default(syn::Lit::Str(value)) => Some(value),
            _ => None,
        });
        let (Some(enum_ref), Some(default)) = (enum_ref, default) else {
            continue;
        };
        let Some(declared) = enums.iter().find(|known| known.name == *enum_ref) else {
            continue;
        };
        let values: Vec<String> = declared.variants.iter().map(EnumVariant::db_str).collect();
        let given = match field.field_type {
            FormFieldType::EnumArray => array_literal::read(&default.value()).unwrap_or_default(),
            _ => vec![default.value()],
        };
        if let Some(unknown) = given.iter().find(|value| !values.contains(value)) {
            return Err(syn::Error::new(
                default.span(),
                say(
                    error::DEFAULT_NOT_IN_ENUM,
                    &[
                        &field.name.to_string(),
                        unknown,
                        &declared.name.to_string(),
                        &values.join(", "),
                    ],
                ),
            ));
        }
    }
    Ok(())
}

/// The enum of an `array(Name)` is declared in the block and stored as text:
/// it is the type of what the array holds, and numbers have none.
pub(crate) fn validate_enum_arrays(enums: &[EnumDef], fields: &[FormFieldDecl]) -> syn::Result<()> {
    for field in fields {
        if field.field_type != FormFieldType::EnumArray {
            continue;
        }
        let Some(name) = field.attrs.iter().find_map(|attr| match attr {
            FormFieldAttr::EnumRef(name) => Some(name),
            _ => None,
        }) else {
            continue;
        };
        let stored_as_text = enums.iter().any(|known| {
            known.name == *name && matches!(known.backing_type, EnumBackingType::Auto)
        });
        if !stored_as_text {
            return Err(syn::Error::new(
                name.span(),
                say(error::ARRAY_ENUM_NOT_TEXT, &[&field.name, name]),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{ast::ModelInput, extend::ExtendDsl};

    fn model(fields: &str) -> syn::Result<ModelInput> {
        syn::parse_str(&format!(
            r#"Book, table: "books", pk: id => i32, enums: {{ Genre: [Roman, Policier = "polar"] }}, {{ {fields} }}"#
        ))
    }

    #[test]
    fn a_default_that_the_enum_stores_is_accepted() {
        for fields in [
            r#"genre: choice [enum(Genre), default: "Roman"]"#,
            r#"genre: choice [enum(Genre), default: "polar"]"#,
            r#"genre: choice [enum(Genre), required]"#,
            r#"genre: choice [enum(Genre), nullable]"#,
        ] {
            assert!(model(fields).is_ok(), "{fields}");
        }
    }

    #[test]
    fn a_default_from_outside_the_enum_is_refused() {
        // `Policier` is the name of the variant: the enum stores `polar`.
        for fields in [
            r#"genre: choice [enum(Genre), default: "Essai"]"#,
            r#"genre: choice [enum(Genre), default: "Policier"]"#,
            r#"genre: choice [enum(Genre), default: "roman"]"#,
            r#"genre: choice [enum(Genre), default: ""]"#,
        ] {
            let Err(error) = model(fields) else {
                panic!("accepted: {fields}");
            };
            assert!(error.to_string().contains("Genre"), "{fields}: {error}");
        }
    }

    #[test]
    fn each_value_of_the_default_of_an_array_is_one_the_enum_stores() {
        for fields in [
            r#"genres: array(Genre) [default: []]"#,
            r#"genres: array(Genre) [default: ["Roman", "polar"]]"#,
        ] {
            assert!(model(fields).is_ok(), "{fields}");
        }
        for fields in [
            r#"genres: array(Genre) [default: ["Roman", "Policier"]]"#,
            r#"genres: array(Genre) [default: [""]]"#,
        ] {
            assert!(model(fields).is_err(), "accepted: {fields}");
        }
    }

    #[test]
    fn an_array_holds_a_text_enum_of_the_block() {
        let level = |fields: &str| {
            syn::parse_str::<ModelInput>(&format!(
                r#"Book, table: "books", pk: id => i32, enums: {{ Level: i16 [Low = 1] }}, {{ {fields} }}"#
            ))
        };
        assert!(level("level: choice [enum(Level), required]").is_ok());
        assert!(level("levels: array(Level) [nullable]").is_err());
        assert!(level("levels: array(Other) [nullable]").is_err());
    }

    #[test]
    fn an_extend_block_is_held_to_the_same_rule() {
        let block = |default: &str| {
            syn::parse_str::<ExtendDsl>(&format!(
                r#"table: "eihwaz_users", enums: {{ Statut: [Actif, Inactif] }}, fields: {{ statut: choice [enum(Statut), default: "{default}"] }}"#
            ))
        };
        assert!(block("Actif").is_ok());
        assert!(block("Banni").is_err());
    }
}
