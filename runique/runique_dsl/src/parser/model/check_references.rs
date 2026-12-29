//! What `meta:`, `relations:` and `owner:` name is a field of the model.
use std::collections::HashSet;

use runique_i18n::keys::crates::dsl::error;
use syn::{Ident, Result};

use crate::{
    ast::{FieldDef, FieldOption, FkAction, KeyDef, MetaDef, RelationDef},
    message::say,
};

/// `meta: { ordering:, unique_together:, indexes: }` reference field names as
/// free-standing idents with no link back to `fields` at parse time: a typo'd
/// or renamed column silently produced dead/broken generated code instead of
/// failing here, where the mistake actually is.
pub(in crate::parser) fn validate_meta_field_refs(
    meta: &Option<MetaDef>,
    seen_field_names: &HashSet<String>,
) -> Result<()> {
    let Some(m) = meta else {
        return Ok(());
    };
    let check = |ident: &Ident| -> Result<()> {
        if !seen_field_names.contains(&ident.to_string()) {
            return Err(syn::Error::new(
                ident.span(),
                say(error::META_UNKNOWN_FIELD, &[ident]),
            ));
        }
        Ok(())
    };
    for (_, ident) in &m.ordering {
        check(ident)?;
    }
    for group in m.unique_together.iter().chain(m.indexes.iter()) {
        for ident in &group.columns {
            check(ident)?;
        }
        for condition in &group.condition {
            check(&condition.field)?;
        }
    }

    if let Some(owner) = &m.owner {
        check(owner)?;
    }

    if let Some(label) = &m.label {
        check(label)?;
    }

    Ok(())
}

/// Each column of a `belongs_to` must be the primary key or a declared field,
/// and `nullable` when an action sets it to NULL: the primary key never is.
pub(in crate::parser) fn validate_belongs_to(
    relations: &[RelationDef],
    pk: &KeyDef,
    fields: &[FieldDef],
) -> Result<()> {
    for rel in relations {
        let RelationDef::BelongsTo {
            via,
            on_delete,
            on_update,
            ..
        } = rel
        else {
            continue;
        };
        let set_null = [on_delete, on_update]
            .iter()
            .any(|a| matches!(a, FkAction::SetNull));
        for via in via {
            let field = fields.iter().find(|f| f.name == *via);
            if field.is_none() && pk.one().is_none_or(|pk| pk.name != *via) {
                return Err(syn::Error::new(
                    via.span(),
                    say(error::BELONGS_TO_UNKNOWN_FIELD, &[via]),
                ));
            }
            let nullable = field.is_some_and(|field| {
                field
                    .options
                    .iter()
                    .any(|o| matches!(o, FieldOption::Nullable))
            });
            if set_null && !nullable {
                return Err(syn::Error::new(
                    via.span(),
                    say(error::BELONGS_TO_SET_NULL_NOT_NULLABLE, &[via]),
                ));
            }
        }
    }
    Ok(())
}

/// `owner` must be a column linked to the model, not a list field or a non-existent one.`
/// any other column never equals the signed-in user's id and the `_owner` check would always fail.
/// right would silently open nothing.
pub(in crate::parser) fn validate_owner(
    meta: &Option<MetaDef>,
    relations: &[RelationDef],
) -> Result<()> {
    let Some(owner) = meta.as_ref().and_then(|m| m.owner.as_ref()) else {
        return Ok(());
    };
    let linked_to_users = relations.iter().any(|rel| {
        matches!(rel, RelationDef::BelongsTo { model, via, .. }
            if via.as_slice() == std::slice::from_ref(owner) && model == "eihwaz_users")
    });
    if linked_to_users {
        return Ok(());
    }
    Err(syn::Error::new(
        owner.span(),
        say(error::OWNER_NOT_LINKED, &[owner]),
    ))
}
