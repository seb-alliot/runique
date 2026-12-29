use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, quote_spanned};
use runique_dsl::{message::say, snake_case};
use runique_i18n::keys::crates::derive_form::error;

use crate::model::{FkAction, ModelInput, RelationDef};

/// Tables provided by the framework: their SeaORM entities are in `runique`, not in `super::`.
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
fn up(levels: usize) -> TokenStream2 {
    let supers = std::iter::repeat_n(quote! { super:: }, levels);
    quote! { #(#supers)* }
}

/// The target entity of a relation, as a path expression.
pub(crate) fn target_entity(target: &syn::Ident) -> TokenStream2 {
    target_entity_at(target, 0)
}

/// The target entity of a relation, as written `depth` modules below the
/// model's own module.
fn target_entity_at(target: &syn::Ident, depth: usize) -> TokenStream2 {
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

/// The SeaORM `ForeignKeyAction` of the ON DELETE / ON UPDATE action `action`.
pub(crate) fn fk_action_tokens(action: FkAction) -> TokenStream2 {
    match action {
        FkAction::NoAction => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::NoAction },
        FkAction::Cascade => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::Cascade },
        FkAction::SetNull => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::SetNull },
        FkAction::Restrict => quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::Restrict },
        FkAction::SetDefault => {
            quote! { ::runique::sea_orm::sea_query::ForeignKeyAction::SetDefault }
        }
    }
}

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
fn variant(rel: &RelationDef) -> Option<(syn::Ident, TokenStream2)> {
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
fn toward_self(rel: &RelationDef, self_model: &syn::Ident) -> bool {
    snake_case(&target_of(rel).to_string()) == snake_case(&self_model.to_string())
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

fn generate_related_impl(rel: &RelationDef) -> TokenStream2 {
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

/// The two hops of a `many_to_many`, as written `depth` modules below the
/// model's own module: from this model down to the junction, then from the
/// junction to the target. The first is the junction's `belongs_to` toward
/// this model the other way round: by its column `via` when written, by the
/// junction's `Related` to this model when not, its only one. The second is
/// the junction's `belongs_to` through `linked`.
fn junction_hops(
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
fn linked_module(relations: &[RelationDef], self_model: &syn::Ident) -> TokenStream2 {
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

/// The columns `rel` takes from another model, each checked at compile
/// time: first that the model declares it (`COLUMNS`), then that it is a
/// `belongs_to` of that model toward the model it must lead to
/// (`BELONGS_TO`). A wrong one would compile and join the wrong rows: it
/// stops the compilation with its message. A `belongs_to` goes through
/// columns of this model, which the DSL already checks: only what it refers
/// to is, the key of its target (`one_field_key_check`) or the columns `to`
/// names there; a framework table has neither list. `self_model` is the model
/// the relation is declared in.
fn column_checks(rel: &RelationDef, self_model: &syn::Ident) -> Vec<TokenStream2> {
    let (kind, model, columns) = match rel {
        RelationDef::BelongsTo { model, via, to, .. } => {
            return match via.as_slice() {
                [via] => vec![one_field_key_check(model, via)],
                _ if is_framework(model) => Vec::new(),
                _ => to
                    .iter()
                    .map(|column| declared_check("belongs_to", model, column))
                    .collect(),
            };
        }
        RelationDef::HasMany { model, .. } | RelationDef::HasOne { model, .. }
            if is_framework(model) =>
        {
            return Vec::new();
        }
        // The target's column goes back to this model.
        RelationDef::HasMany { model, via, .. } => ("has_many", model, vec![(via, self_model)]),
        RelationDef::HasOne { model, via, .. } => ("has_one", model, vec![(via, self_model)]),
        // The junction's `via`, when written, goes to this model; its
        // `linked` to the target.
        RelationDef::ManyToMany {
            model: target,
            through,
            via,
            linked,
        } => {
            let mut columns = vec![(linked, target)];
            if let Some(via) = via {
                columns.insert(0, (via, self_model));
            }
            ("many_to_many", through, columns)
        }
    };
    let module = sibling_module(model);
    columns
        .into_iter()
        .map(|(column, toward)| {
            let name = column.to_string();
            let toward = snake_case(&toward.to_string());
            let declared = declared_check(kind, model, column);
            let not_belongs_to = say(
                error::RELATION_NOT_BELONGS_TO,
                &[&kind, &name, model, &toward],
            );
            quote_spanned! { column.span()=>
                {
                    #declared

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

/// That `model` declares `column`, which a `kind` takes from it.
fn declared_check(kind: &str, model: &syn::Ident, column: &syn::Ident) -> TokenStream2 {
    let module = sibling_module(model);
    let name = column.to_string();
    let unknown = say(error::RELATION_COLUMN_UNKNOWN, &[&kind, model, &name]);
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
        }
    }
}

/// That the primary key of `target` has one column, the one the
/// `belongs_to` through `via` refers to: of a key of several, it would take
/// the first and point at many rows.
fn one_field_key_check(target: &syn::Ident, via: &syn::Ident) -> TokenStream2 {
    let entity = target_entity(target);
    let several = say(error::RELATION_TO_SEVERAL_FIELDS_KEY, &[target, via]);
    quote_spanned! { target.span()=>
        assert!(
            <<<#entity as ::runique::sea_orm::EntityTrait>::PrimaryKey as ::runique::sea_orm::PrimaryKeyTrait>::ValueType
                as ::runique::sea_orm::PrimaryKeyArity>::ARITY == 1,
            #several
        );
    }
}

/// For a `many_to_many`, that `via` is written exactly when it must be, at
/// compile time: when the junction has more than one `belongs_to` toward
/// this model, the way back can't be told without it; when it has only
/// one, `via` is refused, so that a relation has one writing only. `None`
/// for the other kinds. `self_model` is the model the relation is declared
/// in.
fn via_check(rel: &RelationDef, self_model: &syn::Ident) -> Option<TokenStream2> {
    let RelationDef::ManyToMany { through, via, .. } = rel else {
        return None;
    };
    let module = sibling_module(through);
    let toward = snake_case(&self_model.to_string());
    let count = quote! {
        let belongs_to: &[(&str, &str)] = super::#module::BELONGS_TO;
        let mut count = 0;
        let mut i = 0;
        while i < belongs_to.len() {
            if ::runique::forms::__same_name(belongs_to[i].1, #toward) {
                count += 1;
            }
            i += 1;
        }
    };
    let check = match via {
        Some(via) => {
            let useless = say(
                error::RELATION_VIA_USELESS,
                &[via, through, &self_model.to_string()],
            );
            quote_spanned! { via.span()=>
                {
                    #count
                    assert!(count != 1, #useless);
                }
            }
        }
        None => {
            let needed = say(
                error::RELATION_VIA_NEEDED,
                &[through, &self_model.to_string()],
            );
            quote_spanned! { through.span()=>
                {
                    #count
                    assert!(count == 1, #needed);
                }
            }
        }
    };
    Some(check)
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
