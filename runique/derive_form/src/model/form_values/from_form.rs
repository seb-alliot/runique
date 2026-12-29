//! Form data → `ActiveModel`: `admin_from_form`, `admin_partial_update`, and
//! the per-field conversion `extend!{}` shares.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use super::field_value::{field_from_form, field_value, parser};
use crate::model::{
    ast::*,
    entity::{active_model::generated_key, entity_struct::key_rust_type},
};

/// Generates `pub fn admin_from_form(data, id) -> Result<ActiveModel, FormDataError>`
/// This function is used by the admin view to create/update a DB entry from form data (HashMap<String, String>).
pub fn generate_from_str_map(model: &ModelInput) -> TokenStream2 {
    let pk_set = match model.pk.one() {
        Some(pk) => {
            let pk_name = &pk.name;
            // The PK value according to its type
            let new_key = match generated_key(pk.ty) {
                _ if model.key_is_given() => given_key(pk),
                Some(value) => quote! { ::runique::sea_orm::ActiveValue::Set(#value) },
                None => quote! { ::runique::sea_orm::ActiveValue::NotSet },
            };
            quote! {
                let #pk_name = match __id {
                    ::std::option::Option::Some(pk) => ::runique::sea_orm::ActiveValue::Unchanged(pk),
                    ::std::option::Option::None    => #new_key,
                };
            }
        }
        None => {
            let names = model.pk.several();
            let new_values = model.key_fields().map(|field| {
                field_value(field)
                    .unwrap_or_else(|| quote! { ::runique::sea_orm::ActiveValue::NotSet })
            });
            quote! {
                let (#(#names),*) = match __id {
                    ::std::option::Option::Some((#(#names),*)) => {
                        (#(::runique::sea_orm::ActiveValue::Unchanged(#names)),*)
                    }
                    ::std::option::Option::None => (#(#new_values),*),
                };
            }
        }
    };
    let key_names = key_names(model);

    // One assignment per field (auto_now/auto_now_update fields are excluded from Model → ignored)
    let field_assignments: Vec<TokenStream2> =
        columns_but_key(model).filter_map(field_from_form).collect();

    // PK type for signature
    let pk_type = key_rust_type(model);

    quote! {
        /// Builds an `ActiveModel` from a form data map (admin view).
        /// - `id = Some(pk)` → update (Unchanged on PK)
        /// - `id = None`     → creation (NotSet, or a UUIDv7 when the PK type is Uuid or String;
        ///   read from the data, and required, when a `belongs_to` goes through the PK or
        ///   when it is made of several fields)
        #[allow(clippy::needless_update)]
        pub fn admin_from_form(
            __data: &::std::collections::HashMap<::std::string::String, ::std::string::String>,
            __id: ::std::option::Option<#pk_type>,
        ) -> ::std::result::Result<ActiveModel, ::runique::forms::FormDataError> {
            #pk_set
            ::std::result::Result::Ok(ActiveModel {
                #(#key_names,)*
                #(#field_assignments)*
                ..::std::default::Default::default()
            })
        }
    }
}

/// The fields of the `ActiveModel` that hold the key, in its order.
pub(crate) fn key_names(model: &ModelInput) -> Vec<&syn::Ident> {
    match model.pk.one() {
        Some(pk) => vec![&pk.name],
        None => model.pk.several().iter().collect(),
    }
}

/// The declared fields that are not part of the key.
pub(crate) fn columns_but_key(model: &ModelInput) -> impl Iterator<Item = &FieldDef> {
    model.fields.iter().filter(|f| !model.is_key_field(f))
}

/// The key of a new row, read from the form data: missing, it is an error.
fn given_key(pk: &PkDef) -> TokenStream2 {
    let name = pk.name.to_string();
    let parse = parser(&match pk.ty {
        PkType::I32 => FieldType::I32,
        PkType::I64 => FieldType::I64,
        PkType::Uuid => FieldType::Uuid,
        PkType::String => FieldType::String,
    });
    quote! {
        ::runique::sea_orm::ActiveValue::Set(::runique::forms::data::form_data::required(
            ::runique::forms::data::form_data::read(__data, #name, #parse)?,
            #name,
        )?)
    }
}
