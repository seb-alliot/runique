//! The foreign keys of a table.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use crate::model::{
    ModelInput, RelationDef,
    relations::target_path::{target_column, target_entity, target_pk_column},
    schema::fk_action::fk_action_tokens,
};

/// One FK constraint per `belongs_to`: its column references the target
/// entity's table and primary key, read from the entity itself; of several,
/// each references the one it is given in `to (…)`.
pub(crate) fn generate_foreign_keys(model: &ModelInput) -> Vec<TokenStream2> {
    model
        .relations
        .iter()
        .filter_map(|rel| {
            let RelationDef::BelongsTo {
                model: target,
                via,
                to,
                on_delete,
                on_update,
                name,
            } = rel
            else {
                return None;
            };
            let mut via = via.iter().map(ToString::to_string);
            let first = via.next()?;
            let entity = target_entity(target);
            let mut to = to.iter().map(|column| target_column(target, column));
            let first_to = to.next().unwrap_or_else(|| target_pk_column(target));
            let on_delete = fk_action_tokens(*on_delete);
            let on_update = fk_action_tokens(*on_update);
            let name = name.as_ref().map(|name| quote! { .name(#name) });
            Some(quote! {
                .foreign_key(
                    ::runique::schema::ForeignKeyDef::new(#first)
                        .references(::runique::sea_orm::EntityName::table_name(&#entity))
                        .to_column(::runique::sea_orm::ColumnTrait::json_key(&#first_to))
                        #(.and_column(#via, ::runique::sea_orm::ColumnTrait::json_key(&#to)))*
                        .on_delete(#on_delete)
                        .on_update(#on_update)
                        #name
                )
            })
        })
        .collect()
}
