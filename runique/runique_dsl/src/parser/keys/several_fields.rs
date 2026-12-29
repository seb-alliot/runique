//! `pk: (field, field)`: a key made of several fields, and the fields it accepts.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, Result, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

use crate::{
    ast::{FormFieldAttr, FormFieldDecl, FormFieldType, KeyDef, PkDef, RelationDef},
    message::say,
};

/// How many fields may make a key together: SeaORM reads up to twelve.
pub(in crate::parser) const KEY_FIELDS: std::ops::RangeInclusive<usize> = 2..=12;

impl Parse for KeyDef {
    fn parse(input: ParseStream) -> Result<Self> {
        if !input.peek(syn::token::Paren) {
            return PkDef::parse(input).map(KeyDef::One);
        }
        // (guild_id, date_key)
        let content;
        let parens = syn::parenthesized!(content in input);
        let fields: Vec<Ident> = Punctuated::<Ident, Token![,]>::parse_terminated(&content)?
            .into_iter()
            .collect();
        if !KEY_FIELDS.contains(&fields.len()) {
            return Err(syn::Error::new(
                parens.span.join(),
                say(error::PK_FIELD_COUNT, &[&fields.len()]),
            ));
        }
        for (i, field) in fields.iter().enumerate() {
            if fields[..i].contains(field) {
                return Err(syn::Error::new(
                    field.span(),
                    say(error::PK_FIELD_TWICE, &[field]),
                ));
            }
        }
        Ok(KeyDef::Several(fields))
    }
}

/// Whether a field of this type can be part of a key: compared exactly,
/// indexed by the three engines, and written in a URL.
fn may_be_in_a_key(ty: FormFieldType) -> bool {
    use FormFieldType::*;
    matches!(
        ty,
        Text | Email
            | Url
            | Slug
            | Char
            | Int
            | Bigint
            | I8
            | I16
            | U32
            | U64
            | Uuid
            | Date
            | Choice
            | Radio
    )
}

/// Refuses a key of several fields one of which is not a declared field, may
/// be NULL or has a type no key takes; and beside such a key, what refers to
/// a row by one column: a list field, the reverse of a `belongs_to`.
pub(in crate::parser) fn validate_key(
    key: &KeyDef,
    fields: &[FormFieldDecl],
    lists: &[FormFieldDecl],
    relations: &[RelationDef],
) -> Result<()> {
    let KeyDef::Several(names) = key else {
        return Ok(());
    };
    for name in names {
        let refused = |key: &'static str| Err(syn::Error::new(name.span(), say(key, &[name])));
        let Some(field) = fields.iter().find(|f| f.name == *name) else {
            return refused(error::PK_UNKNOWN_FIELD);
        };
        if field
            .attrs
            .iter()
            .any(|a| matches!(a, FormFieldAttr::Nullable))
        {
            return refused(error::PK_FIELD_NULLABLE);
        }
        if !may_be_in_a_key(field.field_type) {
            return refused(error::PK_FIELD_TYPE);
        }
    }
    let by_one_column = lists
        .iter()
        .map(|list| &list.name)
        .chain(relations.iter().filter_map(|rel| match rel {
            RelationDef::BelongsTo { .. } => None,
            RelationDef::HasMany { as_name, .. } | RelationDef::HasOne { as_name, .. } => {
                Some(as_name)
            }
            RelationDef::ManyToMany { model, .. } => Some(model),
        }));
    if let Some(name) = by_one_column.into_iter().next() {
        return Err(syn::Error::new(
            name.span(),
            say(error::PK_SEVERAL_FIELDS_POINTED_AT, &[name]),
        ));
    }
    Ok(())
}
