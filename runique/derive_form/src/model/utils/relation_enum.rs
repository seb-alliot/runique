use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, quote_spanned};
use runique_dsl::{message::say, snake_case};
use runique_i18n::keys::crates::derive_form::error;

use crate::model::{FkAction, ModelInput, RelationDef};

/// Tables provided by the framework — their SeaORM entities are in `runique`, not in `super::`.
const FRAMEWORK_TABLES: &[(&str, &str)] = &[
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
        "::runique::middleware::session::session_db",
    ),
];

fn related_module_tokens(table_name: &str) -> TokenStream2 {
    if let Some((_, module)) = FRAMEWORK_TABLES.iter().find(|(t, _)| *t == table_name) {
        let path: syn::Path = syn::parse_str(&format!("{}::Entity", module)).unwrap();
        quote! { #path }
    } else {
        let module = quote::format_ident!("{}", table_name);
        quote! { super::#module::Entity }
    }
}

/// The target entity of a relation, as a path expression.
pub(crate) fn target_entity(target: &syn::Ident) -> TokenStream2 {
    related_module_tokens(&snake_case(&target.to_string()))
}

/// The target entity's primary key column, read from the entity: a
/// `belongs_to` references it whatever it is named.
pub(crate) fn target_pk_column(target: &syn::Ident) -> TokenStream2 {
    let entity = target_entity(target);
    quote! {
        ::sea_orm::PrimaryKeyToColumn::into_column(
            <<#entity as ::sea_orm::EntityTrait>::PrimaryKey as ::sea_orm::Iterable>::iter()
                .next()
                .expect("an entity has a primary key"),
        )
    }
}

/// The SeaORM `ForeignKeyAction` of the ON DELETE / ON UPDATE action `action`.
pub(crate) fn fk_action_tokens(action: FkAction) -> TokenStream2 {
    match action {
        FkAction::NoAction => quote! { ::sea_orm::sea_query::ForeignKeyAction::NoAction },
        FkAction::Cascade => quote! { ::sea_orm::sea_query::ForeignKeyAction::Cascade },
        FkAction::SetNull => quote! { ::sea_orm::sea_query::ForeignKeyAction::SetNull },
        FkAction::Restrict => quote! { ::sea_orm::sea_query::ForeignKeyAction::Restrict },
        FkAction::SetDefault => quote! { ::sea_orm::sea_query::ForeignKeyAction::SetDefault },
    }
}

/// `Relation` and its `RelationTrait`, written out rather than derived: a
/// `belongs_to` targets the related entity's real primary key and carries
/// its ON DELETE / ON UPDATE actions. Each variant is named after the
/// relation's name (`RelationDef::name`): its column for a `belongs_to`, its
/// `as` for the others. `Related` is only written for a target one relation
/// alone goes to: for two, which one it means can't be told. The columns a
/// relation takes from another model are checked against that model's
/// `COLUMNS`, at compile time.
pub fn generate_relation_enum(model: &ModelInput) -> TokenStream2 {
    let variants: Vec<syn::Ident> = model.relations.iter().map(variant_name).collect();
    let defs: Vec<TokenStream2> = model.relations.iter().map(relation_def).collect();
    let related: Vec<TokenStream2> = model
        .relations
        .iter()
        .filter(|r| alone_toward(r, &model.relations))
        .map(generate_related_impl)
        .collect();
    let checks: Vec<TokenStream2> = model
        .relations
        .iter()
        .flat_map(|r| column_checks(r, &model.name))
        .collect();

    quote! {
        #[derive(Copy, Clone, Debug, ::sea_orm::EnumIter)]
        pub enum Relation {
            #(#variants,)*
        }

        impl ::sea_orm::RelationTrait for Relation {
            fn def(&self) -> ::sea_orm::RelationDef {
                match *self {
                    #(Self::#variants => #defs,)*
                }
            }
        }

        #(#related)*

        const _: () = { #(#checks)* };
    }
}

/// The variant of `rel` in `Relation`: its name, in PascalCase.
fn variant_name(rel: &RelationDef) -> syn::Ident {
    ident_pascal(rel.name())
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

/// Whether `target` is a table of the framework: its entity is written by
/// hand in `runique`, its variants don't follow the DSL's naming.
fn is_framework(target: &syn::Ident) -> bool {
    let table = snake_case(&target.to_string());
    FRAMEWORK_TABLES.iter().any(|(t, _)| *t == table)
}

/// The module of the model `name`, beside this one.
fn sibling_module(name: &syn::Ident) -> syn::Ident {
    quote::format_ident!("{}", snake_case(&name.to_string()))
}

fn relation_def(rel: &RelationDef) -> TokenStream2 {
    match rel {
        RelationDef::BelongsTo {
            model: target,
            via,
            on_delete,
            on_update,
        } => {
            let entity = target_entity(target);
            let via_col = ident_pascal(via);
            let pk_column = target_pk_column(target);
            let on_delete = fk_action_tokens(*on_delete);
            let on_update = fk_action_tokens(*on_update);
            quote! {
                <Entity as ::sea_orm::EntityTrait>::belongs_to(#entity)
                    .from(Column::#via_col)
                    .to(#pk_column)
                    .on_delete(#on_delete)
                    .on_update(#on_update)
                    .into()
            }
        }
        // A framework table keeps the `Related` its entity has.
        RelationDef::HasMany { model: target, .. } if is_framework(target) => {
            let entity = target_entity(target);
            quote! { <Entity as ::sea_orm::EntityTrait>::has_many(#entity).into() }
        }
        RelationDef::HasOne { model: target, .. } if is_framework(target) => {
            let entity = target_entity(target);
            quote! { <Entity as ::sea_orm::EntityTrait>::has_one(#entity).into() }
        }
        // The target's `belongs_to` through `via`, the other way round.
        RelationDef::HasMany {
            model: target, via, ..
        } => {
            let module = sibling_module(target);
            let back = ident_pascal(via);
            quote! {
                <Entity as ::sea_orm::EntityTrait>::has_many_via(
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
                ::sea_orm::RelationTrait::def(&super::#module::Relation::#back).rev()
            }
        }
        // The junction's `belongs_to` toward this model, the other way round.
        RelationDef::ManyToMany { through, via, .. } => {
            let module = sibling_module(through);
            let back = ident_pascal(via);
            quote! {
                <Entity as ::sea_orm::EntityTrait>::has_many_via(
                    super::#module::Entity,
                    super::#module::Relation::#back,
                )
                .into()
            }
        }
    }
}

fn generate_related_impl(rel: &RelationDef) -> TokenStream2 {
    match rel {
        RelationDef::BelongsTo { model: target, .. }
        | RelationDef::HasMany { model: target, .. }
        | RelationDef::HasOne { model: target, .. } => {
            let variant = variant_name(rel);
            let entity_tokens = target_entity(target);
            quote! {
                impl ::sea_orm::Related<#entity_tokens> for Entity {
                    fn to() -> ::sea_orm::RelationDef {
                        Relation::#variant.def()
                    }
                }
            }
        }
        // Through the junction: its `belongs_to` toward this model (`via`),
        // then the one toward the target (`to`).
        RelationDef::ManyToMany {
            model: target,
            through,
            via,
            to,
            ..
        } => {
            let target_entity = target_entity(target);
            let through_module = sibling_module(through);
            let to_variant = ident_pascal(to);
            let via_variant = ident_pascal(via);
            quote! {
                impl ::sea_orm::Related<#target_entity> for Entity {
                    fn to() -> ::sea_orm::RelationDef {
                        super::#through_module::Relation::#to_variant.def()
                    }

                    fn via() -> Option<::sea_orm::RelationDef> {
                        Some(super::#through_module::Relation::#via_variant.def().rev())
                    }
                }
            }
        }
    }
}

/// The columns `rel` takes from another model, each checked at compile
/// time: first that the model declares it (`COLUMNS`), then that it is a
/// `belongs_to` of that model toward the model it must lead to
/// (`BELONGS_TO`). A wrong one would compile and join the wrong rows: it
/// stops the compilation with its message. A `belongs_to` goes through a
/// column of this model, which the DSL already checks; a framework table has
/// neither list. `self_model` is the model the relation is declared in.
fn column_checks(rel: &RelationDef, self_model: &syn::Ident) -> Vec<TokenStream2> {
    let (kind, model, columns) = match rel {
        RelationDef::BelongsTo { .. } => return Vec::new(),
        RelationDef::HasMany { model, .. } | RelationDef::HasOne { model, .. }
            if is_framework(model) =>
        {
            return Vec::new();
        }
        // The target's column goes back to this model.
        RelationDef::HasMany { model, via, .. } => ("has_many", model, vec![(via, self_model)]),
        RelationDef::HasOne { model, via, .. } => ("has_one", model, vec![(via, self_model)]),
        // The junction's `via` goes to this model, its `to` to the target.
        RelationDef::ManyToMany {
            model: target,
            through,
            via,
            to,
            ..
        } => (
            "many_to_many",
            through,
            vec![(via, self_model), (to, target)],
        ),
    };
    let module = sibling_module(model);
    columns
        .into_iter()
        .map(|(column, toward)| {
            let name = column.to_string();
            let toward = snake_case(&toward.to_string());
            let unknown = say(error::RELATION_COLUMN_UNKNOWN, &[&kind, model, &name]);
            let not_belongs_to = say(
                error::RELATION_NOT_BELONGS_TO,
                &[&kind, &name, model, &toward],
            );
            quote_spanned! { column.span()=>
                {
                    let columns: &[&str] = super::#module::COLUMNS;
                    let mut found = false;
                    let mut i = 0;
                    while i < columns.len() {
                        if ::runique::forms::__same_name(columns[i], #name) {
                            found = true;
                        }
                        i += 1;
                    }
                    assert!(found, #unknown);

                    let belongs_to: &[(&str, &str)] = super::#module::BELONGS_TO;
                    let mut found = false;
                    let mut i = 0;
                    while i < belongs_to.len() {
                        if ::runique::forms::__same_name(belongs_to[i].0, #name)
                            && ::runique::forms::__same_name(belongs_to[i].1, #toward)
                        {
                            found = true;
                        }
                        i += 1;
                    }
                    assert!(found, #not_belongs_to);
                }
            }
        })
        .collect()
}

/// `name` in PascalCase (`author_id` gives `AuthorId`), as an identifier.
pub(crate) fn ident_pascal(name: &syn::Ident) -> proc_macro2::Ident {
    quote::format_ident!("{}", pascal_case(&name.to_string()))
}

fn pascal_case(s: &str) -> String {
    s.split('_')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use runique_cli::table_runique::table_name::{
        GROUPES, GROUPES_DROITS, HISTORY, RESET_TOKENS, SESSIONS, USERS, USERS_GROUPES,
    };

    use super::FRAMEWORK_TABLES;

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
