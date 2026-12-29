use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{quote, quote_spanned};
use runique_dsl::message::say;
use runique_i18n::keys::crates::derive_form::error;
use syn::{
    DeriveInput, Ident, Path, Token, bracketed,
    parse::{Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
};

use crate::model::pascal_ident::ident_pascal;

// ─── Attributes parsed from #[form(schema = ..., fields = [...] | fields = All | exclude = [...])] ───

/// Which columns the form takes: listed, all of them, or all but some. One of
/// the three is required: a form taking every column unannounced would take
/// any column added to the model later.
enum Columns {
    Only(Vec<Ident>),
    All,
    Except(Vec<Ident>),
}

struct FormAttrs {
    schema: Path,
    columns: Columns,
}

fn ident_list(input: ParseStream) -> syn::Result<Vec<Ident>> {
    let content;
    bracketed!(content in input);
    let idents: Punctuated<Ident, Token![,]> = content.parse_terminated(Ident::parse, Token![,])?;
    Ok(idents.into_iter().collect())
}

impl Parse for FormAttrs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut schema: Option<Path> = None;
        let mut columns: Option<Columns> = None;

        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![=]>()?;

            let declared = match key.to_string().as_str() {
                "schema" => {
                    schema = Some(input.parse::<Path>()?);
                    None
                }
                "fields" if input.peek(Ident) => {
                    let all: Ident = input.parse()?;
                    if all != "All" {
                        return Err(syn::Error::new(
                            all.span(),
                            say(error::FORM_FIELDS_TAKES_LIST, &[]),
                        ));
                    }
                    Some(Columns::All)
                }
                "fields" => Some(Columns::Only(ident_list(input)?)),
                "exclude" => Some(Columns::Except(ident_list(input)?)),
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        say(error::FORM_UNKNOWN_ATTRIBUTE, &[&other]),
                    ));
                }
            };
            if let Some(declared) = declared
                && columns.replace(declared).is_some()
            {
                return Err(syn::Error::new(
                    key.span(),
                    say(error::FORM_FIELDS_EXCLUDE_CONFLICT, &[]),
                ));
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        let schema = schema.ok_or_else(|| {
            syn::Error::new(Span::call_site(), say(error::FORM_SCHEMA_REQUIRED, &[]))
        })?;
        let columns = columns
            .ok_or_else(|| syn::Error::new(Span::call_site(), say(error::FORM_INCOMPLETE, &[])))?;

        Ok(FormAttrs { schema, columns })
    }
}

// ─── Macro entry point ───────────────────────────────────────────────

pub(crate) fn model_schema(attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let name = &input.ident;

    let attrs = parse_macro_input!(attr as FormAttrs);
    let schema_path = attrs.schema;

    let (fields, exclude) = match attrs.columns {
        Columns::Only(list) => (Some(list), None),
        Columns::All => (None, None),
        Columns::Except(list) => (None, Some(list)),
    };
    // Each name a column of the entity, checked by the compiler: the error
    // lands on the name, not on a panic the first time the form is used.
    let checks = fields.iter().chain(exclude.iter()).flatten().map(|field| {
        let mut variant = ident_pascal(field);
        variant.set_span(field.span());
        quote_spanned! { field.span()=> let _ = #schema_path::Column::#variant; }
    });
    // The key is the database's to set: listed in `fields`, refused here,
    // unless a `belongs_to` goes through it.
    let key_checks = fields.iter().flatten().map(|field| {
        let name = field.to_string();
        let message = say(error::FORM_PRIMARY_KEY_FIELD, &[&name]);
        quote_spanned! { field.span()=>
            assert!(
                <#schema_path::Entity as ::runique::auth::model_meta::ModelMeta>::KEY_IS_GIVEN
                    || !::runique::forms::__same_name(#schema_path::PRIMARY_KEY, #name),
                #message
            );
        }
    });
    let column_check = quote! { const _: () = { #(#checks)* #(#key_checks)* }; };

    let fields_expr = ident_list_to_expr(fields);
    let exclude_expr = ident_list_to_expr(exclude);

    let model_impls = quote! {
        impl ::runique::forms::FormEntity for #name {
            type Entity = #schema_path::Entity;
        }
        impl #name {
            pub const objects: ::runique::macros::database::objects::Objects<#schema_path::Entity> =
                ::runique::macros::database::objects::Objects::new();
        }
    };

    let expanded = quote! {
        #[derive(::runique::serde::Serialize, Debug, Clone)]
        #[serde(crate = "::runique::serde")]
        #[serde(transparent)]
        pub struct #name {
            pub form: ::runique::forms::Forms,
        }

        impl ::runique::forms::traits::runique_form::FormAccess for #name {
            ::runique::impl_form_access!(model);
        }

        impl ::runique::forms::traits::model_form::ModelForm for #name {
            fn schema() -> &'static ::runique::schema::ModelSchema {
                #schema_path::schema()
            }
            fn fields() -> Option<&'static [&'static str]> {
                #fields_expr
            }
            fn exclude() -> Option<&'static [&'static str]> {
                #exclude_expr
            }
        }

        #model_impls

        #column_check
    };

    TokenStream::from(expanded)
}

fn ident_list_to_expr(idents: Option<Vec<Ident>>) -> proc_macro2::TokenStream {
    match idents {
        Some(list) => {
            let lits: Vec<syn::LitStr> = list
                .iter()
                .map(|id| syn::LitStr::new(&id.to_string(), id.span()))
                .collect();
            quote! { Some(&[#(#lits),*]) }
        }
        None => quote! { None },
    }
}
