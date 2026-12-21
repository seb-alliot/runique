use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::{
    ModelInput, RelationDef,
    generator::{generate_column, generate_pk},
    utils::relation_enum::{fk_action_tokens, target_entity, target_pk_column},
};

// ── FK in generate_schema ───────────────────────────────────

/// `PRIMARY_KEY` and `schema()` of a model: its `ModelSchema`, with its primary
/// key, its columns, its foreign keys and its meta. All of them by the name of
/// the field, which the forms and the admin use: only the entity and the
/// migrations know a column named otherwise (`column:`, `columns:`).
pub fn generate_schema(model: &ModelInput) -> TokenStream2 {
    let name = &model.name;
    let table = &model.table;
    let pk_name = model.pk.name.to_string();
    let pk = generate_pk(&model.pk, model.key_is_given());
    let columns: Vec<TokenStream2> = model
        .fields
        .iter()
        .map(|f| generate_column(f, &model.enums))
        .collect();
    let fks: Vec<TokenStream2> = generate_foreign_keys(model);
    let meta = generate_meta(model);
    let column_names: Vec<String> = std::iter::once(pk_name.clone())
        .chain(model.fields.iter().map(|f| f.name.to_string()))
        .collect();
    let (fk_columns, fk_targets): (Vec<String>, Vec<String>) = model
        .relations
        .iter()
        .filter_map(|rel| match rel {
            RelationDef::BelongsTo { model, via, .. } => {
                Some((via.to_string(), runique_dsl::snake_case(&model.to_string())))
            }
            _ => None,
        })
        .unzip();

    quote! {
        /// The primary key's field. `#[form]` refuses it, since the database
        /// sets it, unless a `belongs_to` goes through it.
        pub const PRIMARY_KEY: &str = #pk_name;
        /// The model's fields that have a column, by the name of the field: a
        /// relation of another model that goes through one of them checks
        /// it here, at compile time.
        pub const COLUMNS: &[&str] = &[#(#column_names),*];
        /// Each `belongs_to` of the model, its column and the model it goes
        /// to: a relation of another model that goes back through one of
        /// them checks here, at compile time, that it goes back to itself.
        pub const BELONGS_TO: &[(&str, &str)] = &[#((#fk_columns, #fk_targets)),*];
        pub fn schema() -> ::runique::schema::ModelSchema {
            ::runique::schema::ModelSchema::new(stringify!(#name))
                .table_name(#table)
                #pk
                #(#columns)*
                #(#fks)*
                #meta
                .build()
                .unwrap()
        }
    }
}

/// One FK constraint per `belongs_to`: its column references the target
/// entity's table and primary key, read from the entity itself.
fn generate_foreign_keys(model: &ModelInput) -> Vec<TokenStream2> {
    model
        .relations
        .iter()
        .filter_map(|rel| {
            let RelationDef::BelongsTo {
                model: target,
                via,
                on_delete,
                on_update,
            } = rel
            else {
                return None;
            };
            let via = via.to_string();
            let entity = target_entity(target);
            let pk_column = target_pk_column(target);
            let on_delete = fk_action_tokens(*on_delete);
            let on_update = fk_action_tokens(*on_update);
            Some(quote! {
                .foreign_key(
                    ::runique::schema::ForeignKeyDef::new(#via)
                        .references(::sea_orm::EntityName::table_name(&#entity))
                        .to_column(::sea_orm::ColumnTrait::json_key(&#pk_column))
                        .on_delete(#on_delete)
                        .on_update(#on_update)
                )
            })
        })
        .collect()
}

fn generate_meta(model: &ModelInput) -> TokenStream2 {
    let Some(meta) = &model.meta else {
        return quote! {};
    };

    let ordering: Vec<TokenStream2> = meta
        .ordering
        .iter()
        .map(|(desc, field)| {
            let field_str = field.to_string();
            if *desc {
                quote! { .order_by(#field_str, ::runique::schema::OrderDir::Desc) }
            } else {
                quote! { .order_by(#field_str, ::runique::schema::OrderDir::Asc) }
            }
        })
        .collect();

    let unique_together: Vec<TokenStream2> = meta
        .unique_together
        .iter()
        .map(|group| {
            let fields: Vec<String> = group.columns.iter().map(|f| f.to_string()).collect();
            quote! { .unique_together(vec![#(#fields.to_string()),*]) }
        })
        .collect();

    let indexes: Vec<TokenStream2> = meta
        .indexes
        .iter()
        .map(|group| {
            let fields: Vec<String> = group.columns.iter().map(|f| f.to_string()).collect();
            let name = group.name.as_ref().map(|name| quote! { .name(#name) });
            quote! { .index(::runique::schema::IndexDef::new(vec![#(#fields.to_string()),*]) #name) }
        })
        .collect();

    let verbose = meta
        .verbose_name
        .as_ref()
        .map(|v| {
            quote! {
                .verbose_name(#v)
            }
        })
        .unwrap_or_default();

    let verbose_plural = meta
        .verbose_name_plural
        .as_ref()
        .map(|v| {
            quote! {
                .verbose_name_plural(#v)
            }
        })
        .unwrap_or_default();

    quote! {
        #(#ordering)*
        #(#unique_together)*
        #(#indexes)*
        #verbose
        #verbose_plural
    }
}
