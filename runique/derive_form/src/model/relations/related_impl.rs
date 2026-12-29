//! The `Related` impls of a model.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

use super::{linked_tables::junction_hops, target_path::target_entity};
use crate::model::{RelationDef, pascal_ident::ident_pascal};

pub(crate) fn generate_related_impl(rel: &RelationDef) -> TokenStream2 {
    match rel {
        RelationDef::BelongsTo { model: target, .. }
        | RelationDef::HasMany { model: target, .. }
        | RelationDef::HasOne { model: target, .. } => {
            let Some(name) = rel.name() else {
                return TokenStream2::new();
            };
            let variant = ident_pascal(&name);
            let entity_tokens = target_entity(target);
            quote! {
                impl ::runique::sea_orm::Related<#entity_tokens> for Entity {
                    fn to() -> ::runique::sea_orm::RelationDef {
                        Relation::#variant.def()
                    }
                }
            }
        }
        // Through the junction: its `belongs_to` toward this model, then
        // the one toward the target (`linked`).
        RelationDef::ManyToMany {
            model: target,
            through,
            via,
            linked,
        } => {
            let target_entity = target_entity(target);
            let (back, forward) = junction_hops(through, via.as_ref(), linked, 0);
            quote! {
                impl ::runique::sea_orm::Related<#target_entity> for Entity {
                    fn to() -> ::runique::sea_orm::RelationDef {
                        #forward
                    }

                    fn via() -> Option<::runique::sea_orm::RelationDef> {
                        Some(#back)
                    }
                }
            }
        }
    }
}
