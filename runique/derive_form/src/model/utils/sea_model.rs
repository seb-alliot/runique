use proc_macro2::{Ident, TokenStream as TokenStream2};
use quote::quote;

use crate::model::{FieldDef, FieldOption, FieldType, FormFieldType, ModelInput, PkType};

// ── Struct SeaORM Model ───────────────────────────────────────

/// The SeaORM `Model` struct of a model, on its table: its primary key, then
/// one field per declared field.
pub fn generate_sea_model(model: &ModelInput) -> TokenStream2 {
    let table = &model.table;
    let pk_field = generate_pk_field(model);
    let fields: Vec<TokenStream2> = model.fields.iter().map(generate_model_field).collect();

    let debug = generate_model_debug(
        std::iter::once((&model.pk.name, false))
            .chain(model.fields.iter().map(|f| (&f.name, is_secret(f)))),
    );

    quote! {
        #[derive(Clone, PartialEq, ::sea_orm::DeriveEntityModel, ::serde::Serialize, ::serde::Deserialize)]
        #[sea_orm(table_name = #table)]
        pub struct Model {
            #pk_field
            #(#fields)*
        }

        #debug
    }
}

/// Whether `field` holds a password's hash: never printed, never serialized,
/// never shown by the admin.
pub(crate) fn is_secret(field: &FieldDef) -> bool {
    field.field_type == FormFieldType::Password
}

/// What keeps a secret field of a `Model` out of its JSON, and so out of the
/// templates and the API answers. Read back from that JSON, the row has no
/// password when the column is `nullable`, an unusable one otherwise.
pub(crate) fn skip_secret(nullable: bool) -> TokenStream2 {
    if nullable {
        quote! { #[serde(skip_serializing, default)] }
    } else {
        quote! {
            #[serde(skip_serializing, default = "::runique::security::password::unusable_hash")]
        }
    }
}

/// `Debug` of a `Model` whose `fields` are named with whether each is secret:
/// as the derive writes it, a secret shown as `***`.
pub(crate) fn generate_model_debug<'a>(
    fields: impl Iterator<Item = (&'a Ident, bool)>,
) -> TokenStream2 {
    let shown = fields.map(|(name, secret)| {
        let written = name.to_string();
        let label = written.trim_start_matches("r#");
        let value = if secret {
            quote! { &"***" }
        } else {
            quote! { &self.#name }
        };
        quote! { .field(#label, #value) }
    });
    quote! {
        impl ::std::fmt::Debug for Model {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.debug_struct("Model") #(#shown)* .finish()
            }
        }
    }
}

/// The Rust type of a primary key of type `ty`.
pub fn pk_rust_type(ty: PkType) -> TokenStream2 {
    match ty {
        PkType::I32 => quote! { i32 },
        PkType::I64 => quote! { i64 },
        PkType::Uuid => quote! { ::sea_orm::prelude::Uuid },
        PkType::String => quote! { ::std::string::String },
    }
}

/// The `column_name` SeaORM needs for a field whose column has another name;
/// nothing when they are the same.
fn column_name_attr(name: &Ident, column: &str) -> Option<TokenStream2> {
    (name != column).then(|| quote! { #[sea_orm(column_name = #column)] })
}

fn generate_pk_field(model: &ModelInput) -> TokenStream2 {
    let name = &model.pk.name;
    let ty = pk_rust_type(model.pk.ty);
    let column_name = column_name_attr(name, &model.pk.column);
    let primary_key = if model.key_is_given() {
        quote! { #[sea_orm(primary_key, auto_increment = false)] }
    } else {
        quote! { #[sea_orm(primary_key)] }
    };
    quote! {
        #primary_key
        #column_name
        pub #name: #ty,
    }
}

/// The field of the SeaORM `Model` for `field`: its Rust type, in an `Option`
/// when it is nullable, its `column_type` when SeaORM needs it, and the name
/// of its column when it isn't the field's.
pub(crate) fn generate_model_field(field: &FieldDef) -> TokenStream2 {
    let name = &field.name;
    let nullable = field
        .options
        .iter()
        .any(|o| matches!(o, FieldOption::Nullable));
    let column_type = field.column_type();
    let base_ty = field_type_to_rust(&column_type);
    let column_type_attr = column_type
        .sea_orm_column_type()
        .map(|ty| quote! { #[sea_orm(column_type = #ty)] });

    let ty = if nullable {
        quote! { Option<#base_ty> }
    } else {
        quote! { #base_ty }
    };

    let secret_attr = is_secret(field).then(|| skip_secret(nullable));
    let column_name = column_name_attr(name, &field.column);

    quote! {
        #column_type_attr
        #column_name
        #secret_attr
        pub #name: #ty,
    }
}

/// The Rust type a column of type `ty` is read into.
pub(crate) fn field_type_to_rust(ty: &FieldType) -> TokenStream2 {
    match ty {
        FieldType::String | FieldType::Text | FieldType::Char | FieldType::Varchar(_) => {
            quote! { String }
        }
        FieldType::I8 => quote! { i8 },
        FieldType::I16 => quote! { i16 },
        FieldType::I32 => quote! { i32 },
        FieldType::I64 => quote! { i64 },
        FieldType::U32 => quote! { u32 },
        FieldType::U64 => quote! { u64 },
        FieldType::F32 => quote! { f32 },
        FieldType::F64 => quote! { f64 },
        FieldType::Decimal(_) => quote! { ::runique::sea_orm::prelude::Decimal },
        FieldType::Bool => quote! { bool },
        FieldType::Date => quote! { ::chrono::NaiveDate },
        FieldType::Time => quote! { ::chrono::NaiveTime },
        FieldType::Datetime | FieldType::Timestamp => quote! { ::chrono::NaiveDateTime },
        FieldType::TimestampTz => quote! { ::chrono::DateTime<::chrono::Utc> },
        FieldType::Uuid => quote! { ::sea_orm::prelude::Uuid },
        FieldType::Json | FieldType::JsonBinary => quote! { runique::serde_json::Value },
        FieldType::Binary(_) | FieldType::VarBinary(_) | FieldType::Blob => quote! { Vec<u8> },
        FieldType::Inet | FieldType::Cidr | FieldType::MacAddress | FieldType::Interval => {
            quote! { String }
        }
        FieldType::TextArray => quote! { Vec<String> },
        FieldType::IntArray => quote! { Vec<i32> },
        FieldType::EnumArray(name) => quote! { Vec<#name> },
        FieldType::Enum(name) => quote! { #name },
    }
}
