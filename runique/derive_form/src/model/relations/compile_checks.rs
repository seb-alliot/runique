//! What the compiler checks of a relation: that the columns it names exist, with the type of the key.
use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, quote_spanned};
use runique_dsl::{message::say, snake_case};
use runique_i18n::keys::crates::derive_form::error;

use super::target_path::{is_framework, sibling_module, target_entity};
use crate::model::RelationDef;

/// The columns `rel` takes from another model, each checked at compile
/// time: first that the model declares it (`COLUMNS`), then that it is a
/// `belongs_to` of that model toward the model it must lead to
/// (`BELONGS_TO`). A wrong one would compile and join the wrong rows: it
/// stops the compilation with its message. A `belongs_to` goes through
/// columns of this model, which the DSL already checks: only what it refers
/// to is, the key of its target (`one_field_key_check`) or the columns `to`
/// names there; a framework table has neither list. `self_model` is the model
/// the relation is declared in.
pub(crate) fn column_checks(rel: &RelationDef, self_model: &syn::Ident) -> Vec<TokenStream2> {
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
pub(crate) fn via_check(rel: &RelationDef, self_model: &syn::Ident) -> Option<TokenStream2> {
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
