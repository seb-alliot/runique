//! Where the entity of a relation's target is, seen from the model.
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use runique_dsl::snake_case;

use crate::model::pascal_ident::ident_pascal;

/// Tables provided by the framework: their SeaORM entities are in `runique`, not in `super::`.
pub(crate) const FRAMEWORK_TABLES: &[(&str, &str)] = &[
    ("eihwaz_users", "::runique::auth::user"),
    ("eihwaz_groupes", "::runique::auth::permissions::group"),
    (
        "eihwaz_groupes_droits",
        "::runique::auth::permissions::group_rights",
    ),
    (
        "eihwaz_users_groupes",
        "::runique::auth::permissions::user_groups",
    ),
    (
        "eihwaz_sessions",
        "::runique::auth::session::store::session_db",
    ),
];

/// The entity of `table_name`, as written `depth` modules below the model's
/// own module: a framework table by its absolute path, a model beside this
/// one through as many `super::` as it takes to come back up.
fn related_module_tokens(table_name: &str, depth: usize) -> TokenStream2 {
    if let Some((_, module)) = FRAMEWORK_TABLES.iter().find(|(t, _)| *t == table_name) {
        let path: syn::Path = syn::parse_str(&format!("{}::Entity", module)).unwrap();
        quote! { #path }
    } else {
        let module = quote::format_ident!("{}", table_name);
        let up = up(depth + 1);
        quote! { #up #module::Entity }
    }
}

/// `super::` written `levels` times.
pub(crate) fn up(levels: usize) -> TokenStream2 {
    let supers = std::iter::repeat_n(quote! { super:: }, levels);
    quote! { #(#supers)* }
}

/// The target entity of a relation, as a path expression.
pub(crate) fn target_entity(target: &syn::Ident) -> TokenStream2 {
    target_entity_at(target, 0)
}

/// The target entity of a relation, as written `depth` modules below the
/// model's own module.
pub(crate) fn target_entity_at(target: &syn::Ident, depth: usize) -> TokenStream2 {
    related_module_tokens(&snake_case(&target.to_string()), depth)
}

/// The target entity's primary key column, read from the entity: a
/// `belongs_to` references it whatever it is named.
pub(crate) fn target_pk_column(target: &syn::Ident) -> TokenStream2 {
    let entity = target_entity(target);
    quote! {
        ::runique::sea_orm::PrimaryKeyToColumn::into_column(
            <<#entity as ::runique::sea_orm::EntityTrait>::PrimaryKey as ::runique::sea_orm::Iterable>::iter()
                .next()
                .expect("an entity has a primary key"),
        )
    }
}

/// The column `name` of the target entity, as a path expression.
pub(crate) fn target_column(target: &syn::Ident, name: &syn::Ident) -> TokenStream2 {
    let table = snake_case(&target.to_string());
    let column = ident_pascal(name);
    match FRAMEWORK_TABLES.iter().find(|(t, _)| *t == table) {
        Some((_, module)) => {
            let path: syn::Path = syn::parse_str(module).unwrap();
            quote! { #path::Column::#column }
        }
        None => {
            let module = sibling_module(target);
            quote! { super::#module::Column::#column }
        }
    }
}

/// Whether `target` is a table of the framework: its entity is written by
/// hand in `runique`, its variants don't follow the DSL's naming.
pub(crate) fn is_framework(target: &syn::Ident) -> bool {
    let table = snake_case(&target.to_string());
    FRAMEWORK_TABLES.iter().any(|(t, _)| *t == table)
}

/// The module of the model `name`, beside this one.
pub(crate) fn sibling_module(name: &syn::Ident) -> syn::Ident {
    quote::format_ident!("{}", snake_case(&name.to_string()))
}
