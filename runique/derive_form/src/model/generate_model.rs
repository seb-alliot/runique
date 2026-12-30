//! Everything `model!{}` generates, one piece after the other.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::{
    ast::{self, *},
    engine_support::check_engine_support,
    entity::{active_model::generate_active_model, entity_struct::generate_sea_model},
    enum_types::{enum_columns, generate_enum_label_resolver, generate_enums},
    form::model_form::generate_admin_form,
    form_values::{from_form::generate_from_str_map, partial_update::generate_partial_update},
    list_tables::{generate_admin_lists, generate_lists},
    model_meta::generate_model_meta,
    relations::relation_enum::generate_relation_enum,
    schema::{columns::generate_unique_fields, table_schema::generate_schema},
};

pub(crate) fn model_impl(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let model = syn::parse_macro_input!(input as ast::ModelInput);
    if let Err(e) = check_engine_support(&model) {
        return e.to_compile_error().into();
    }
    let generated = generate(&model);
    proc_macro::TokenStream::from(generated)
}

pub fn generate(model: &ModelInput) -> TokenStream2 {
    let enums = generate_enums(model);
    let schema = generate_schema(model);
    let sea_model = generate_sea_model(model);
    let relation_enum = generate_relation_enum(model);
    let active_model = generate_active_model(model);
    let from_str_map: TokenStream2 = generate_from_str_map(model);
    let partial_update: TokenStream2 = generate_partial_update(model);
    let admin_form = generate_admin_form(model);
    let unique_fields = generate_unique_fields(model);
    let enum_labels = generate_enum_label_resolver(enum_columns(&model.fields));
    let lists = generate_lists(model);
    let admin_lists = generate_admin_lists(&model.lists);
    let model_meta = generate_model_meta(model);
    quote! {
        #enums
        #schema
        #sea_model
        #relation_enum
        #active_model
        #from_str_map
        #partial_update
        #admin_form
        #unique_fields
        #enum_labels
        #lists
        #admin_lists
        #model_meta
    }
}
