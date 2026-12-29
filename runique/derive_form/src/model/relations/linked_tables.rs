//! `linked::`: the tables reached through a third one.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use runique_dsl::snake_case;

use super::{
    relation_enum::toward_self,
    target_path::{sibling_module, target_entity_at, up},
};
use crate::model::{RelationDef, pascal_ident::ident_pascal};

/// The two hops of a `many_to_many`, as written `depth` modules below the
/// model's own module: from this model down to the junction, then from the
/// junction to the target. The first is the junction's `belongs_to` toward
/// this model the other way round: by its column `via` when written, by the
/// junction's `Related` to this model when not, its only one. The second is
/// the junction's `belongs_to` through `linked`.
pub(crate) fn junction_hops(
    through: &syn::Ident,
    via: Option<&syn::Ident>,
    linked: &syn::Ident,
    depth: usize,
) -> (TokenStream2, TokenStream2) {
    let junction = sibling_module(through);
    let to_junction = up(depth + 1);
    let to_self = up(depth);
    let back = match via {
        Some(via) => {
            let via = ident_pascal(via);
            quote! {
                ::runique::sea_orm::RelationTrait::def(&#to_junction #junction::Relation::#via).rev()
            }
        }
        None => quote! {
            <#to_junction #junction::Entity as ::runique::sea_orm::Related<#to_self Entity>>::to().rev()
        },
    };
    let linked = ident_pascal(linked);
    let forward = quote! {
        ::runique::sea_orm::RelationTrait::def(&#to_junction #junction::Relation::#linked)
    };
    (back, forward)
}

/// The module `linked` of the model: one `Linked` per `many_to_many`, the
/// way `find_linked` reaches its target. Each one is named after its path,
/// one module per word of it: `linked::<junction>::<Linked>`, or
/// `linked::<junction>::<via>::<Linked>` when `via` is written. Two paths
/// that differ give two names; the DSL refuses the same path twice. A
/// `belongs_to`, `has_many` or `has_one` toward the model itself has a
/// `Linked` too, `linked::<Variant>`, named after its variant in `Relation`.
/// Nothing is written for a model without either.
pub(crate) fn linked_module(relations: &[RelationDef], self_model: &syn::Ident) -> TokenStream2 {
    // The relations toward the model itself, other than `many_to_many`.
    let own: Vec<TokenStream2> = relations
        .iter()
        .filter(|rel| toward_self(rel, self_model))
        .filter_map(self_linked_type)
        .collect();

    // The junctions in the order they first come, each with its paths.
    let mut junctions: Vec<(String, Vec<&RelationDef>)> = Vec::new();
    for rel in relations {
        let RelationDef::ManyToMany { through, .. } = rel else {
            continue;
        };
        let name = snake_case(&through.to_string());
        match junctions.iter_mut().find(|(n, _)| *n == name) {
            Some((_, paths)) => paths.push(rel),
            None => junctions.push((name, vec![rel])),
        }
    }
    if own.is_empty() && junctions.is_empty() {
        return TokenStream2::new();
    }

    let modules = junctions.iter().map(|(name, paths)| {
        let module = quote::format_ident!("{}", name);
        let direct = paths
            .iter()
            .filter(|rel| matches!(rel, RelationDef::ManyToMany { via: None, .. }))
            .map(|rel| linked_type(rel, 2));
        // The paths that write `via`, one module per `via` column.
        let mut vias: Vec<(String, Vec<&RelationDef>)> = Vec::new();
        for rel in paths {
            let RelationDef::ManyToMany { via: Some(via), .. } = rel else {
                continue;
            };
            let via = via.to_string();
            match vias.iter_mut().find(|(v, _)| *v == via) {
                Some((_, rels)) => rels.push(rel),
                None => vias.push((via, vec![rel])),
            }
        }
        let by_via = vias.iter().map(|(via, rels)| {
            let via = quote::format_ident!("{}", via);
            let types = rels.iter().map(|rel| linked_type(rel, 3));
            quote! {
                pub mod #via {
                    #(#types)*
                }
            }
        });
        quote! {
            pub mod #module {
                #(#direct)*
                #(#by_via)*
            }
        }
    });

    quote! {
        /// The `many_to_many` of the model, one `Linked` each, by its path:
        /// `find_linked(linked::<junction>::[<via>::]<Linked>)`; and the
        /// other relations toward the model itself, by their variant:
        /// `find_linked(linked::<Variant>)`.
        pub mod linked {
            #(#own)*
            #(#modules)*
        }
    }
}

/// The `Linked` of a `belongs_to`, `has_many` or `has_one` toward the model
/// itself, named after its variant in `Relation`: the variant's one hop.
/// `None` for a `many_to_many`, which has its own (`linked_type`).
fn self_linked_type(rel: &RelationDef) -> Option<TokenStream2> {
    let name = ident_pascal(&rel.name()?);
    Some(quote! {
        #[derive(Clone, Copy, Debug)]
        pub struct #name;

        impl ::runique::sea_orm::Linked for #name {
            type FromEntity = super::Entity;
            type ToEntity = super::Entity;

            fn link(&self) -> ::std::vec::Vec<::runique::sea_orm::LinkDef> {
                ::std::vec![::runique::sea_orm::RelationTrait::def(&super::Relation::#name)]
            }
        }
    })
}

/// The `Linked` of the `many_to_many` `rel`, written `depth` modules below
/// the model's own module, named after its `linked` column in PascalCase.
fn linked_type(rel: &RelationDef, depth: usize) -> TokenStream2 {
    let RelationDef::ManyToMany {
        model: target,
        through,
        via,
        linked,
    } = rel
    else {
        return TokenStream2::new();
    };
    let name = ident_pascal(linked);
    let to_self = up(depth);
    let target_entity = target_entity_at(target, depth);
    let (back, forward) = junction_hops(through, via.as_ref(), linked, depth);
    quote! {
        #[derive(Clone, Copy, Debug)]
        pub struct #name;

        impl ::runique::sea_orm::Linked for #name {
            type FromEntity = #to_self Entity;
            type ToEntity = #target_entity;

            fn link(&self) -> ::std::vec::Vec<::runique::sea_orm::LinkDef> {
                ::std::vec![#back, #forward]
            }
        }
    }
}
