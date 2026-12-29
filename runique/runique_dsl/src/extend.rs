//! `extend!{}`: adds fields to a framework table. Reuses the `model!{}` field
//! and enum grammar.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, LitStr, Token, braced,
    parse::{Parse, ParseStream},
};

use crate::{
    ast::{EnumDef, FormFieldAttr, FormFieldDecl},
    message::say,
    parser::enums::enum_default::{validate_enum_arrays, validate_enum_defaults},
};

/// The framework tables `extend!{}` accepts.
const EXTENDABLE: [&str; 2] = ["eihwaz_users", "eihwaz_groupes"];

/// A parsed `extend!{}`: the framework table it extends, and the enums and
/// fields it adds.
pub struct ExtendDsl {
    pub table: String,
    pub enums: Vec<EnumDef>,
    pub fields: Vec<FormFieldDecl>,
}

impl Parse for ExtendDsl {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let kw: Ident = input.parse()?;
        if kw != "table" {
            return Err(syn::Error::new(
                kw.span(),
                say(error::EXTEND_EXPECTED_TABLE, &[]),
            ));
        }
        input.parse::<Token![:]>()?;
        let table: LitStr = input.parse()?;
        // Any other table would get a key outside the framework's own: groups
        // could then be given rights on it, the rights table included.
        if !EXTENDABLE.contains(&table.value().as_str()) {
            return Err(syn::Error::new(
                table.span(),
                say(error::EXTEND_TABLE_NOT_EXTENDABLE, &[&table.value()]),
            ));
        }
        input.parse::<Token![,]>()?;

        // enums: { ... } optional — reuses the model parser (EnumDef: Parse).
        let mut enums = Vec::new();
        if input.peek(Ident) {
            let peek: Ident = input.fork().parse()?;
            if peek == "enums" {
                input.parse::<Ident>()?;
                input.parse::<Token![:]>()?;
                let enum_content;
                braced!(enum_content in input);
                while !enum_content.is_empty() {
                    enums.push(EnumDef::parse(&enum_content)?);
                }
                let _ = input.parse::<Token![,]>();
            }
        }

        let kw: Ident = input.parse()?;
        if kw != "fields" {
            return Err(syn::Error::new(
                kw.span(),
                say(error::EXTEND_EXPECTED_FIELDS, &[]),
            ));
        }
        input.parse::<Token![:]>()?;
        let fields_content;
        braced!(fields_content in input);

        let mut fields = Vec::new();
        while !fields_content.is_empty() {
            let field = FormFieldDecl::parse(&fields_content)?;
            if field.field_type.is_list() {
                return Err(syn::Error::new(
                    field.name.span(),
                    say(error::EXTEND_LIST_FIELD, &[]),
                ));
            }
            // The table is Runique's own: its columns keep the names of the
            // fields.
            if field
                .attrs
                .iter()
                .any(|a| matches!(a, FormFieldAttr::Column(_)))
            {
                return Err(syn::Error::new(
                    field.name.span(),
                    say(error::EXTEND_COLUMN, &[&field.name]),
                ));
            }
            fields.push(field);
        }
        let _ = input.parse::<Token![,]>();
        validate_enum_arrays(&enums, &fields)?;
        validate_enum_defaults(&enums, &fields)?;

        Ok(ExtendDsl {
            table: table.value(),
            enums,
            fields,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::ExtendDsl;

    fn parse(src: &str) -> syn::Result<ExtendDsl> {
        syn::parse_str::<ExtendDsl>(src)
    }

    #[test]
    fn table_enums_and_fields_are_read() {
        let dsl = parse(
            r#"table: "eihwaz_users", enums: { A: [X], B: [Y, Z] }, fields: { bio: textarea, age: int [nullable], }"#,
        )
        .expect("parses");
        assert_eq!(dsl.table, "eihwaz_users");
        assert_eq!(dsl.enums.len(), 2);
        assert_eq!(dsl.fields.len(), 2);
    }

    #[test]
    fn enums_block_is_optional() {
        let dsl = parse(r#"table: "eihwaz_users", fields: { bio: textarea }"#).expect("parses");
        assert!(dsl.enums.is_empty());
        assert_eq!(dsl.fields.len(), 1);
    }

    #[test]
    fn list_fields_are_refused_on_framework_tables() {
        assert!(
            parse(
                r#"table: "eihwaz_users", enums: { T: [A] }, fields: { tags: checkbox [enum(T)] }"#
            )
            .is_err()
        );
    }

    #[test]
    fn only_the_accounts_and_the_groups_can_be_extended() {
        for table in ["eihwaz_users", "eihwaz_groupes"] {
            let src = format!(r#"table: "{table}", fields: {{ bio: text }}"#);
            assert!(parse(&src).is_ok(), "{table}");
        }
        for table in [
            "eihwaz_groupes_droits",
            "eihwaz_users_groupes",
            "users",
            "profiles",
        ] {
            let src = format!(r#"table: "{table}", fields: {{ bio: text }}"#);
            let error = parse(&src)
                .err()
                .unwrap_or_else(|| panic!("{table} accepted"));
            assert!(error.to_string().contains(table), "{error}");
        }
    }

    #[test]
    fn misplaced_keywords_are_refused() {
        assert!(parse(r#"tbl: "eihwaz_users", fields: { bio: text }"#).is_err());
        assert!(parse(r#"table: "eihwaz_users", columns: { bio: text }"#).is_err());
    }

    #[test]
    fn a_column_name_is_refused_on_framework_tables() {
        assert!(
            parse(r#"table: "eihwaz_users", fields: { bio: text [column: "about"] }"#).is_err()
        );
    }
}
