//! The `default` of a field drawn from an enum.
use runique_i18n::keys::crates::dsl::error;

use crate::{
    ast::{EnumDef, EnumVariant, FormFieldAttr, FormFieldDecl},
    message::say,
};

/// The `default` of a field drawn from an enum of the block is one of the
/// values the enum stores, never a value from elsewhere: a migration that
/// takes a value out of the enum puts the rows that hold it back to that
/// default. An enum that is not declared in the block is not looked at.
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
        if !values.contains(&default.value()) {
            return Err(syn::Error::new(
                default.span(),
                say(
                    error::DEFAULT_NOT_IN_ENUM,
                    &[
                        &field.name.to_string(),
                        &default.value(),
                        &declared.name.to_string(),
                        &values.join(", "),
                    ],
                ),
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
