use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use runique_dsl::snake_case;

use super::{
    compile_checks::{column_checks, via_check},
    linked_tables::linked_module,
    related_impl::generate_related_impl,
    target_path::{is_framework, sibling_module, target_column, target_entity, target_pk_column},
};
use crate::model::{
    ModelInput, RelationDef, pascal_ident::ident_pascal, schema::fk_action::fk_action_tokens,
};

/// `Relation` and its `RelationTrait`, written out rather than derived: a
/// `belongs_to` targets the related entity's real primary key and carries
/// its ON DELETE / ON UPDATE actions. Each variant is named after the
/// relation's name (`RelationDef::name`): its column for a `belongs_to`, its
/// `as` for a `has_many` or a `has_one`. A `many_to_many` has no variant: it
/// goes through two hops, and is reached by its `Linked` (`linked_module`).
/// `Related` is only written for a target one relation alone goes to: for
/// two, which one it means can't be told. Never toward the model itself:
/// `find_related` joins without aliases, so its own table would appear twice
/// in the query, which the database refuses; such a relation gets a `Linked`
/// instead, which `find_linked` joins under an alias. The columns a relation takes from
/// another model are checked against that model's `COLUMNS`, at compile time.
pub fn generate_relation_enum(model: &ModelInput) -> TokenStream2 {
    let (variants, defs): (Vec<syn::Ident>, Vec<TokenStream2>) =
        model.relations.iter().filter_map(variant).unzip();
    let related: Vec<TokenStream2> = model
        .relations
        .iter()
        .filter(|r| alone_toward(r, &model.relations))
        .filter(|r| !toward_self(r, &model.name))
        .map(generate_related_impl)
        .collect();
    let linked = linked_module(&model.relations, &model.name);
    let checks: Vec<TokenStream2> = model
        .relations
        .iter()
        .flat_map(|r| column_checks(r, &model.name))
        .chain(
            model
                .relations
                .iter()
                .filter_map(|r| via_check(r, &model.name)),
        )
        .collect();

    quote! {
        #[derive(Copy, Clone, Debug, ::runique::sea_orm::EnumIter)]
        pub enum Relation {
            #(#variants,)*
        }

        impl ::runique::sea_orm::RelationTrait for Relation {
            fn def(&self) -> ::runique::sea_orm::RelationDef {
                match *self {
                    #(Self::#variants => #defs,)*
                }
            }
        }

        #(#related)*

        #linked

        const _: () = { #(#checks)* };
    }
}

/// The variant of `rel` in `Relation`, named after it in PascalCase, and
/// what it joins; `None` for a `many_to_many`, which has none.
pub(crate) fn variant(rel: &RelationDef) -> Option<(syn::Ident, TokenStream2)> {
    Some((ident_pascal(&rel.name()?), relation_def(rel)?))
}

/// The model `rel` goes to.
fn target_of(rel: &RelationDef) -> &syn::Ident {
    match rel {
        RelationDef::BelongsTo { model, .. }
        | RelationDef::HasMany { model, .. }
        | RelationDef::HasOne { model, .. }
        | RelationDef::ManyToMany { model, .. } => model,
    }
}

/// Whether `rel` is the only relation of `relations` toward its model.
fn alone_toward(rel: &RelationDef, relations: &[RelationDef]) -> bool {
    let target = snake_case(&target_of(rel).to_string());
    relations
        .iter()
        .filter(|other| snake_case(&target_of(other).to_string()) == target)
        .count()
        == 1
}

/// Whether `rel` goes to `self_model`, the model that declares it.
pub(crate) fn toward_self(rel: &RelationDef, self_model: &syn::Ident) -> bool {
    snake_case(&target_of(rel).to_string()) == snake_case(&self_model.to_string())
}

/// What the variant of `rel` joins; `None` for a `many_to_many`.
fn relation_def(rel: &RelationDef) -> Option<TokenStream2> {
    let def = match rel {
        RelationDef::BelongsTo {
            model: target,
            via,
            to,
            on_delete,
            on_update,
            name,
        } => {
            let entity = target_entity(target);
            let via: Vec<syn::Ident> = via.iter().map(ident_pascal).collect();
            // Several columns are a tuple, one is itself.
            let from = match via.as_slice() {
                [one] => quote! { Column::#one },
                several => quote! { (#(Column::#several),*) },
            };
            let to = match to.is_empty() {
                true => target_pk_column(target),
                false => {
                    let to = to.iter().map(|column| target_column(target, column));
                    quote! { (#(#to),*) }
                }
            };
            let on_delete = fk_action_tokens(*on_delete);
            let on_update = fk_action_tokens(*on_update);
            let name = name.as_ref().map(|name| quote! { .fk_name(#name) });
            quote! {
                <Entity as ::runique::sea_orm::EntityTrait>::belongs_to(#entity)
                    .from(#from)
                    .to(#to)
                    .on_delete(#on_delete)
                    .on_update(#on_update)
                    #name
                    .into()
            }
        }
        // A framework table keeps the `Related` its entity has.
        RelationDef::HasMany { model: target, .. } if is_framework(target) => {
            let entity = target_entity(target);
            quote! { <Entity as ::runique::sea_orm::EntityTrait>::has_many(#entity).into() }
        }
        RelationDef::HasOne { model: target, .. } if is_framework(target) => {
            let entity = target_entity(target);
            quote! { <Entity as ::runique::sea_orm::EntityTrait>::has_one(#entity).into() }
        }
        // The target's `belongs_to` through `via`, the other way round.
        RelationDef::HasMany {
            model: target, via, ..
        } => {
            let module = sibling_module(target);
            let back = ident_pascal(via);
            quote! {
                <Entity as ::runique::sea_orm::EntityTrait>::has_many_via(
                    super::#module::Entity,
                    super::#module::Relation::#back,
                )
                .into()
            }
        }
        RelationDef::HasOne {
            model: target, via, ..
        } => {
            let module = sibling_module(target);
            let back = ident_pascal(via);
            quote! {
                ::runique::sea_orm::RelationTrait::def(&super::#module::Relation::#back).rev()
            }
        }
        RelationDef::ManyToMany { .. } => return None,
    };
    Some(def)
}

#[cfg(test)]
mod tests {
    use super::super::target_path::FRAMEWORK_TABLES;
    use runique_cli::table_runique::table_name::{
        GROUPES, GROUPES_DROITS, HISTORY, RESET_TOKENS, SESSIONS, USERS, USERS_GROUPES,
    };

    // A relation to a framework table names it as the command creates it.
    #[test]
    fn each_framework_table_is_one_of_the_command() {
        let created = [
            USERS,
            GROUPES,
            GROUPES_DROITS,
            USERS_GROUPES,
            SESSIONS,
            HISTORY,
            RESET_TOKENS,
        ];
        for (table, _) in FRAMEWORK_TABLES {
            assert!(created.contains(table), "{table}");
        }
    }
}
