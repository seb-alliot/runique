//! The blocks of a model: `enums:`, the fields, `relations:`, `meta:`.
use std::collections::HashSet;

use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, Result, Token,
    parse::{Parse, ParseStream},
};

use super::column_case::ColumnCase;
use crate::{
    ast::{EnumDef, FieldDef, FormFieldAttr, FormFieldDecl, KeyDef, MetaDef, RelationDef},
    message::say,
    parser::form_field::form_field_to_field_def,
    transform_name::{pascal_case, snake_case},
};

/// `(fields, form_fields, lists, column_names)`: the SQL-level `FieldDef`s
/// derived from each declaration, the raw declarations themselves (needed
/// downstream to generate SeaORM form-field registration code), the list
/// fields (no column), and the names of the fields that have a column (fed
/// into the `meta:` check).
type FieldsBlock = (
    Vec<FieldDef>,
    Vec<FormFieldDecl>,
    Vec<FormFieldDecl>,
    HashSet<String>,
);

/// Optional `enums: { Name [Variant, ...], ... }` block, right after the header.
pub(in crate::parser) fn parse_optional_enums_block(input: ParseStream) -> Result<Vec<EnumDef>> {
    let mut enums = Vec::new();
    if !input.peek(Ident) {
        return Ok(enums);
    }
    let peek: Ident = input.fork().parse()?;
    if peek != "enums" {
        return Ok(enums);
    }
    input.parse::<Ident>()?;
    input.parse::<Token![:]>()?;
    let enum_content;
    syn::braced!(enum_content in input);
    let mut seen_enum_names: HashSet<String> = HashSet::new();
    while !enum_content.is_empty() {
        let def = EnumDef::parse(&enum_content)?;
        if !seen_enum_names.insert(def.name.to_string()) {
            return Err(syn::Error::new(
                def.name.span(),
                say(error::ENUM_DUPLICATE, &[&def.name]),
            ));
        }
        enums.push(def);
    }
    let _ = input.parse::<Token![,]>();
    Ok(enums)
}

/// Methods a SeaORM `Model` already has (`ModelTrait`, `IntoActiveModel`): a
/// list field becomes a method of the same name on the model.
const RESERVED_LIST_NAMES: &[&str] = &[
    "get",
    "set",
    "try_set",
    "delete",
    "find_related",
    "find_linked",
    "find_linked_recursive",
    "get_primary_key_value",
    "get_value_type",
    "into_active_model",
];

/// The required anonymous `{ name: type [opts], ... }` fields block.
/// The primary key's name is pre-seeded into the returned name set so a field
/// re-declaring it (`pk: id => i32, { id: text }`) is caught by the caller
/// instead of silently shadowing the primary key downstream. A key made of
/// fields has no name of its own: they are all here. A field without
/// its own `column:` gets the one `columns:` gives it.
pub(in crate::parser) fn parse_fields_block(
    input: ParseStream,
    pk: &KeyDef,
    case: Option<ColumnCase>,
) -> Result<FieldsBlock> {
    let own_name = pk.one().map(|pk| pk.name.to_string());
    let mut fields = Vec::new();
    let mut form_fields = Vec::new();
    let mut lists = Vec::new();
    let mut seen_field_names: HashSet<String> = own_name.clone().into_iter().collect();
    let mut column_names: HashSet<String> = own_name.into_iter().collect();
    let mut seen_columns: HashSet<String> =
        pk.one().map(|pk| pk.column.clone()).into_iter().collect();

    let ff_content;
    syn::braced!(ff_content in input);
    while !ff_content.is_empty() {
        let mut ff = FormFieldDecl::parse(&ff_content)?;
        if !seen_field_names.insert(ff.name.to_string()) {
            return Err(syn::Error::new(
                ff.name.span(),
                say(error::FIELD_DUPLICATE, &[&ff.name]),
            ));
        }
        if ff.field_type.is_list() {
            if RESERVED_LIST_NAMES.contains(&ff.name.to_string().as_str()) {
                return Err(syn::Error::new(
                    ff.name.span(),
                    say(error::LIST_FIELD_RESERVED_NAME, &[&ff.name]),
                ));
            }
            lists.push(ff);
            continue;
        }
        if let Some(case) = case
            && !ff
                .attrs
                .iter()
                .any(|a| matches!(a, FormFieldAttr::Column(_)))
        {
            ff.attrs.push(FormFieldAttr::Column(case.column(&ff.name)));
        }
        let column = ff.column();
        if !seen_columns.insert(column.clone()) {
            return Err(syn::Error::new(
                ff.name.span(),
                say(error::COLUMN_DUPLICATE, &[&ff.name, &column]),
            ));
        }
        column_names.insert(ff.name.to_string());
        fields.push(form_field_to_field_def(&ff));
        form_fields.push(ff);
    }
    let _ = input.parse::<Token![,]>();

    Ok((fields, form_fields, lists, column_names))
}

/// Optional `relations: { belongs_to: ..., has_many: ..., ... }` block.
pub(in crate::parser) fn parse_optional_relations_block(
    input: ParseStream,
) -> Result<Vec<RelationDef>> {
    let mut relations = Vec::new();
    if !input.peek(Ident) {
        return Ok(relations);
    }
    let peek: Ident = input.fork().parse()?;
    if peek != "relations" {
        return Ok(relations);
    }
    input.parse::<Ident>()?;
    input.parse::<Token![:]>()?;
    let rel_content;
    syn::braced!(rel_content in input);
    let mut seen_relations: HashSet<(&'static str, String, String)> = HashSet::new();
    // The names of the variants of the entity's `Relation`, one per relation.
    let mut seen_names: HashSet<String> = HashSet::new();
    while !rel_content.is_empty() {
        let rel = RelationDef::parse(&rel_content)?;
        // A relation is the same one when it goes through the same columns.
        let (kind, model_ident, columns) = match &rel {
            RelationDef::BelongsTo { model, via, .. } => {
                let via: Vec<String> = via.iter().map(ToString::to_string).collect();
                ("belongs_to", model, via.join(" "))
            }
            RelationDef::HasMany { model, via, .. } => ("has_many", model, via.to_string()),
            RelationDef::HasOne { model, via, .. } => ("has_one", model, via.to_string()),
            // `via` is written only when it must be: a path has one writing.
            RelationDef::ManyToMany {
                model,
                through,
                via,
                linked,
            } => {
                // The junction by its module: `PlatTag` and `plat_tag` are one.
                let through = snake_case(&through.to_string());
                let via = via.as_ref().map(|v| v.to_string()).unwrap_or_default();
                ("many_to_many", model, format!("{through} {via} {linked}"))
            }
        };
        let key = (kind, model_ident.to_string(), columns);
        if !seen_relations.insert(key.clone()) {
            return Err(syn::Error::new(
                model_ident.span(),
                say(error::RELATION_DUPLICATE, &[&key.0, &key.1]),
            ));
        }
        // A `many_to_many` has no variant: its `Linked` is named after its
        // path, which the check above keeps unique.
        if let Some(name) = rel.name()
            && !seen_names.insert(pascal_case(&name.to_string()))
        {
            return Err(syn::Error::new(
                name.span(),
                say(error::RELATION_NAME_TWICE, &[&name]),
            ));
        }
        relations.push(rel);
    }
    let _ = input.parse::<Token![,]>();
    Ok(relations)
}

/// Optional `meta: { ordering:, unique_together:, ... }` block.
pub(in crate::parser) fn parse_optional_meta_block(input: ParseStream) -> Result<Option<MetaDef>> {
    if !input.peek(Ident) {
        return Ok(None);
    }
    let peek: Ident = input.fork().parse()?;
    if peek != "meta" {
        return Ok(None);
    }
    input.parse::<Ident>()?;
    input.parse::<Token![:]>()?;
    let meta_content;
    syn::braced!(meta_content in input);
    Ok(Some(MetaDef::parse(&meta_content)?))
}
