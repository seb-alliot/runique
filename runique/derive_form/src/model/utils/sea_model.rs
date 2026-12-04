use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::{FieldDef, FieldOption, FieldType, ModelInput, PkType};

// ── Struct SeaORM Model ───────────────────────────────────────

/// The SeaORM `Model` struct of a model, on its table: its primary key, then
/// one field per declared field.
pub fn generate_sea_model(model: &ModelInput) -> TokenStream2 {
    let table = &model.table;
    let pk_field = generate_pk_field(model);
    let fields: Vec<TokenStream2> = model.fields.iter().map(generate_model_field).collect();

    quote! {
        #[derive(Clone, Debug, PartialEq, ::sea_orm::DeriveEntityModel, ::serde::Serialize, ::serde::Deserialize)]
        #[sea_orm(table_name = #table)]
        pub struct Model {
            #pk_field
            #(#fields)*
        }
    }
}

/// The Rust type of a primary key of type `ty`.
pub fn pk_rust_type(ty: PkType) -> TokenStream2 {
    match ty {
        PkType::I32 => quote! { i32 },
        PkType::I64 => quote! { i64 },
        PkType::Uuid => quote! { ::sea_orm::prelude::Uuid },
    }
}

fn generate_pk_field(model: &ModelInput) -> TokenStream2 {
    let name = &model.pk.name;
    let ty = pk_rust_type(model.pk.ty);
    quote! {
        #[sea_orm(primary_key)]
        pub #name: #ty,
    }
}

/// The field of the SeaORM `Model` for `field`: its Rust type, in an `Option`
/// when it is nullable, and its `column_type` when SeaORM needs it.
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

    quote! {
        #column_type_attr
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
        FieldType::Enum(name) => quote! { #name },
    }
}
