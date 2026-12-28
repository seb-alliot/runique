//! Form data → `ActiveModel`: `admin_from_form`, `admin_partial_update`, and
//! the per-field conversion `extend!{}` shares.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::ast::*;

/// Generates `pub fn admin_from_form(data, id) -> Result<ActiveModel, FormDataError>`
/// This function is used by the admin view to create/update a DB entry from form data (HashMap<String, String>).
pub fn generate_from_str_map(model: &ModelInput) -> TokenStream2 {
    let pk_set = match model.pk.one() {
        Some(pk) => {
            let pk_name = &pk.name;
            // The PK value according to its type
            let new_key = match crate::model::utils::generated_key(pk.ty) {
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
    let pk_type = crate::model::utils::key_rust_type(model);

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
fn key_names(model: &ModelInput) -> Vec<&syn::Ident> {
    match model.pk.one() {
        Some(pk) => vec![&pk.name],
        None => model.pk.several().iter().collect(),
    }
}

/// The declared fields that are not part of the key.
fn columns_but_key(model: &ModelInput) -> impl Iterator<Item = &FieldDef> {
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

/// Builds an `ActiveModel` for partial updates: only fields present in `data` are `Set`,
/// absent fields stay `NotSet` so SeaORM skips them entirely (no overwrite).
pub fn generate_partial_update(model: &ModelInput) -> TokenStream2 {
    let key_names = key_names(model);
    let pk_set = match key_names.as_slice() {
        [pk_name] => quote! { let #pk_name = __id; },
        names => quote! { let (#(#names),*) = __id; },
    };

    let pk_type = crate::model::utils::key_rust_type(model);

    let field_assignments: Vec<TokenStream2> = columns_but_key(model)
        .filter_map(field_from_partial)
        .collect();

    quote! {
        /// Builds an `ActiveModel` for partial updates: only fields present in `data` are set.
        /// Fields absent from the map stay `NotSet`: SeaORM won't touch them.
        #[allow(clippy::needless_update)]
        pub fn admin_partial_update(
            __data: &::std::collections::HashMap<::std::string::String, ::std::string::String>,
            __id: #pk_type,
        ) -> ::std::result::Result<ActiveModel, ::runique::forms::FormDataError> {
            #pk_set
            ::std::result::Result::Ok(ActiveModel {
                #(#key_names: ::runique::sea_orm::ActiveValue::Unchanged(#key_names),)*
                #(#field_assignments)*
                ..::std::default::Default::default()
            })
        }
    }
}

/// How a field's raw string is read into its Rust type: a `&str -> Option<T>`
/// closure handed to `runique::forms::data::form_data::read`.
fn parser(ty: &FieldType) -> TokenStream2 {
    match ty {
        FieldType::Bool => quote! { |v: &str| ::runique::forms::data::column_value::parse_bool(v) },
        FieldType::I8
        | FieldType::I16
        | FieldType::I32
        | FieldType::I64
        | FieldType::U32
        | FieldType::U64 => {
            let rust = crate::model::utils::sea_model::field_type_to_rust(ty);
            quote! { |v: &str| v.parse::<#rust>().ok() }
        }
        FieldType::F32 | FieldType::F64 => {
            let rust = crate::model::utils::sea_model::field_type_to_rust(ty);
            quote! { |v: &str| v.replace(',', ".").parse::<#rust>().ok().filter(|x| x.is_finite()) }
        }
        FieldType::Decimal(_) => quote! {
            |v: &str| ::runique::sea_orm::prelude::Decimal::from_str_exact(&v.replace(',', ".")).ok()
        },
        FieldType::Date => {
            quote! { |v: &str| ::runique::chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d").ok() }
        }
        FieldType::Time => quote! {
            |v: &str| ::runique::forms::fields::parse_time(v)
        },
        FieldType::Datetime | FieldType::Timestamp => {
            quote! { |v: &str| ::runique::forms::fields::parse_datetime_local(v) }
        }
        FieldType::TimestampTz => {
            quote! { |v: &str| ::runique::forms::fields::parse_utc_datetime(v) }
        }
        FieldType::Uuid => {
            quote! { |v: &str| ::runique::sea_orm::prelude::Uuid::parse_str(v).ok() }
        }
        FieldType::Json | FieldType::JsonBinary => quote! {
            |v: &str| ::runique::serde_json::from_str::<::runique::serde_json::Value>(v).ok()
        },
        FieldType::TextArray
        | FieldType::IntArray
        | FieldType::TimestampArray
        | FieldType::EnumArray(_) => {
            let rust = crate::model::utils::sea_model::field_type_to_rust(ty);
            quote! { |v: &str| ::runique::serde_json::from_str::<#rust>(v).ok() }
        }
        FieldType::Enum(name) => quote! { |v: &str| v.parse::<#name>().ok() },
        FieldType::Binary(_) | FieldType::VarBinary(_) | FieldType::Blob => {
            quote! { |v: &str| ::runique::forms::fields::decode_binary(v) }
        }
        FieldType::String
        | FieldType::Text
        | FieldType::Char
        | FieldType::Varchar(_)
        | FieldType::Inet
        | FieldType::Cidr
        | FieldType::MacAddress
        | FieldType::Interval => quote! { |v: &str| Some(v.to_string()) },
    }
}

/// The value expression for one field in `admin_from_form`: read from the
/// form data, an error if it's there but unreadable. `None` for columns the
/// form never sets (`auto_now`, `auto_now_update`).
fn field_value(field: &FieldDef) -> Option<TokenStream2> {
    let has = |wanted: fn(&FieldOption) -> bool| field.options.iter().any(wanted);
    if has(|o| matches!(o, FieldOption::AutoNow | FieldOption::AutoNowUpdate)) {
        return None;
    }
    let nullable = has(|o| matches!(o, FieldOption::Nullable));
    let name = field.name.to_string();
    let ty = field.column_type();
    let parse = parser(&ty);

    // Nothing submitted for these leaves the stored value as it is: a password
    // (no new one typed), a file or bytes (no new upload).
    let keep_when_absent = matches!(
        field.field_type,
        FormFieldType::Password
            | FormFieldType::Image
            | FormFieldType::Audio
            | FormFieldType::Video
            | FormFieldType::Document
            | FormFieldType::File
    ) || matches!(
        ty,
        FieldType::Binary(_) | FieldType::VarBinary(_) | FieldType::Blob
    );

    let value = if field.field_type == FormFieldType::Password {
        quote! { ::runique::forms::data::form_data::password(&v, #name)? }
    } else {
        quote! { v }
    };
    let set = if nullable {
        quote! { ::runique::sea_orm::ActiveValue::Set(Some(#value)) }
    } else {
        quote! { ::runique::sea_orm::ActiveValue::Set(#value) }
    };
    // Not in the data at all (the form doesn't have the field): with a
    // default or NULL allowed, the column is left out of the write, so an
    // INSERT gets the database default and an UPDATE keeps the stored value.
    let has_default = has(|o| matches!(o, FieldOption::Default(_)));
    let missing_left_out = keep_when_absent || has_default || nullable;

    // Sent but empty: what an empty input means for this type.
    let absent = if keep_when_absent {
        quote! { ::runique::sea_orm::ActiveValue::NotSet }
    } else if nullable {
        quote! { ::runique::sea_orm::ActiveValue::Set(None) }
    } else {
        match ty {
            // An unchecked box isn't sent at all.
            FieldType::Bool => quote! { ::runique::sea_orm::ActiveValue::Set(false) },
            FieldType::String
            | FieldType::Text
            | FieldType::Char
            | FieldType::Varchar(_)
            | FieldType::Inet
            | FieldType::Cidr
            | FieldType::MacAddress
            | FieldType::Interval => {
                quote! { ::runique::sea_orm::ActiveValue::Set(::std::string::String::new()) }
            }
            _ => quote! {
                return ::std::result::Result::Err(
                    ::runique::forms::FormDataError::Required(#name.to_string()),
                )
            },
        }
    };

    let missing = if missing_left_out {
        quote! { ::runique::sea_orm::ActiveValue::NotSet }
    } else {
        absent.clone()
    };

    Some(quote! {
        match ::runique::forms::data::form_data::read(__data, #name, #parse)? {
            Some(v) => #set,
            None if __data.contains_key(#name) => #absent,
            None => #missing,
        }
    })
}

/// `field: value,` read from the form data for `admin_from_form`; `None` for
/// columns the form never sets (`auto_now`, `auto_now_update`).
pub(crate) fn field_from_form(field: &FieldDef) -> Option<TokenStream2> {
    let fname = &field.name;
    let value = field_value(field)?;
    Some(quote! { #fname: #value, })
}

/// Same as [`field_from_form`] for `admin_partial_update`: a key absent from
/// the data leaves the column untouched (`NotSet`).
pub(crate) fn field_from_partial(field: &FieldDef) -> Option<TokenStream2> {
    let fname = &field.name;
    let name = fname.to_string();
    let value = field_value(field)?;
    Some(quote! {
        #fname: if __data.contains_key(#name) { #value } else { ::runique::sea_orm::ActiveValue::NotSet },
    })
}
