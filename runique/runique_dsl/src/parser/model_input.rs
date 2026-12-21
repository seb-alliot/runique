//! `model! { Name, table: "...", pk: id => i32, enums: {...}, { fields }, relations: {...}, meta: {...} }`
//! The top-level DSL invocation. `Parse` is split into one function per
//! concern (header, `enums:` block, fields block, `relations:`/`meta:`
//! trailing blocks) so a parsing failure in one area points at a small,
//! independently readable/testable function instead of a single ~170-line
//! `parse`.
use std::collections::HashSet;

use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, LitStr, Result, Token,
    parse::{Parse, ParseStream},
};

use super::{
    enum_default::{validate_enum_arrays, validate_enum_defaults},
    form_field::form_field_to_field_def,
    pk::validate_key,
    sql_identifier::{validate_changed_from, validate_sql_identifier},
};
use crate::{
    ast::{
        EnumDef, FieldDef, FieldOption, FkAction, FormFieldAttr, FormFieldDecl, KeyDef, MetaDef,
        ModelInput, RelationDef,
    },
    message::say,
    transform_name::{camel_case, pascal_case, snake_case},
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

/// `columns:`, how the columns of a model are written from its fields.
#[derive(Clone, Copy)]
enum ColumnCase {
    Camel,
    Snake,
}

impl ColumnCase {
    fn column(self, field: &Ident) -> String {
        let field = field.to_string();
        match self {
            ColumnCase::Camel => camel_case(&field),
            ColumnCase::Snake => snake_case(&field),
        }
    }
}

impl Parse for ColumnCase {
    fn parse(input: ParseStream) -> Result<Self> {
        let case: Ident = input.parse()?;
        match case.to_string().as_str() {
            "camelCase" => Ok(ColumnCase::Camel),
            "snake_case" => Ok(ColumnCase::Snake),
            other => Err(syn::Error::new(
                case.span(),
                say(error::UNKNOWN_COLUMN_CASE, &[&other]),
            )),
        }
    }
}

/// `ModelName, table: "...", pk: name => type,` (or `pk: (field, field),`): the three always-present,
/// always-in-order header fields, and the optional `changed_from:` and
/// `columns:` between `table:` and `pk:`.
struct ModelHeader {
    name: Ident,
    table: LitStr,
    changed_from: Option<String>,
    columns: Option<ColumnCase>,
    pk: KeyDef,
}

fn parse_header(input: ParseStream) -> Result<ModelHeader> {
    // EihwazUsers,
    let name: Ident = input.parse()?;
    input.parse::<Token![,]>()?;

    // table: "eihwaz_users",
    let table_kw: Ident = input.parse()?;
    if table_kw != "table" {
        return Err(syn::Error::new(
            table_kw.span(),
            say(error::EXPECTED_TABLE_KEYWORD, &[]),
        ));
    }
    input.parse::<Token![:]>()?;
    let table: LitStr = input.parse()?;
    validate_sql_identifier(&table)?;
    // The table name is the model's rights key: an `eihwaz_` one would be a
    // framework table under a key the framework doesn't know, open to groups.
    if table.value().starts_with("eihwaz_") {
        return Err(syn::Error::new(
            table.span(),
            say(error::FRAMEWORK_TABLE_NAME, &[]),
        ));
    }
    input.parse::<Token![,]>()?;

    // changed_from: "old_table", columns: camelCase,  — optional, then pk: id => i32,
    let mut changed_from = None;
    let mut pk_kw: Ident = input.parse()?;
    if pk_kw == "renamed_from" {
        return Err(syn::Error::new(
            pk_kw.span(),
            say(error::RENAMED_FROM_REPLACED, &[]),
        ));
    }
    if pk_kw == "changed_from" {
        input.parse::<Token![:]>()?;
        let old: LitStr = input.parse()?;
        validate_changed_from(&old)?;
        // A framework table is never renamed into a model's.
        if old.value().starts_with("eihwaz_") {
            return Err(syn::Error::new(
                old.span(),
                say(error::FRAMEWORK_TABLE_RENAME, &[]),
            ));
        }
        changed_from = Some(old.value());
        input.parse::<Token![,]>()?;
        pk_kw = input.parse()?;
    }
    let mut columns = None;
    if pk_kw == "columns" {
        input.parse::<Token![:]>()?;
        columns = Some(ColumnCase::parse(input)?);
        input.parse::<Token![,]>()?;
        pk_kw = input.parse()?;
    }
    if pk_kw != "pk" {
        return Err(syn::Error::new(
            pk_kw.span(),
            say(error::EXPECTED_PK_KEYWORD, &[]),
        ));
    }
    input.parse::<Token![:]>()?;
    let mut pk = KeyDef::parse(input)?;
    if let (Some(case), KeyDef::One(pk)) = (columns, &mut pk) {
        pk.column = case.column(&pk.name);
    }
    input.parse::<Token![,]>()?;

    Ok(ModelHeader {
        name,
        table,
        changed_from,
        columns,
        pk,
    })
}

/// Optional `enums: { Name [Variant, ...], ... }` block, right after the header.
fn parse_optional_enums_block(input: ParseStream) -> Result<Vec<EnumDef>> {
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
fn parse_fields_block(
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
fn parse_optional_relations_block(input: ParseStream) -> Result<Vec<RelationDef>> {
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
fn parse_optional_meta_block(input: ParseStream) -> Result<Option<MetaDef>> {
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

/// `meta: { ordering:, unique_together:, indexes: }` reference field names as
/// free-standing idents with no link back to `fields` at parse time: a typo'd
/// or renamed column silently produced dead/broken generated code instead of
/// failing here, where the mistake actually is.
fn validate_meta_field_refs(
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
fn validate_belongs_to(relations: &[RelationDef], pk: &KeyDef, fields: &[FieldDef]) -> Result<()> {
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

impl Parse for ModelInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let header = parse_header(input)?;
        let enums = parse_optional_enums_block(input)?;
        let (fields, form_fields, lists, column_names) =
            parse_fields_block(input, &header.pk, header.columns)?;
        let relations = parse_optional_relations_block(input)?;
        let meta = parse_optional_meta_block(input)?;
        let _ = input.parse::<Token![,]>();
        validate_meta_field_refs(&meta, &column_names)?;
        validate_enum_arrays(&enums, &form_fields)?;
        validate_enum_defaults(&enums, &form_fields)?;
        validate_enum_defaults(&enums, &lists)?;
        validate_key(&header.pk, &form_fields, &lists, &relations)?;
        validate_belongs_to(&relations, &header.pk, &fields)?;
        validate_owner(&meta, &relations)?;

        Ok(ModelInput {
            name: header.name,
            table: header.table.value(),
            changed_from: header.changed_from,
            pk: header.pk,
            enums,
            fields,
            relations,
            meta,
            form_fields,
            lists,
        })
    }
}

/// `owner` must be a column linked to the model, not a list field or a non-existent one.`
/// any other column never equals the signed-in user's id and the `_owner` check would always fail.
/// right would silently open nothing.
fn validate_owner(meta: &Option<MetaDef>, relations: &[RelationDef]) -> Result<()> {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses a full `model! { ... }` body from a DSL string.
    fn parse_model(src: &str) -> syn::Result<ModelInput> {
        syn::parse_str::<ModelInput>(src)
    }

    const BASE_FIELDS: &str = r#"{ name: text, }"#;

    #[test]
    fn table_name_plain_identifier_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS},"#),
            true,
        );
    }

    // `changed_from` after `table:`: optional, a plain identifier, never a
    // table of the framework. The macro only carries it.
    #[test]
    fn a_table_can_say_what_it_was_changed_from() {
        let with = parse_model(&format!(
            r#"Test, table: "bakery", changed_from: "shop", pk: id => i32, {BASE_FIELDS},"#
        ))
        .unwrap();
        assert_eq!(with.table, "bakery");
        assert_eq!(with.changed_from.as_deref(), Some("shop"));

        let without = parse_model(&format!(
            r#"Test, table: "bakery", pk: id => i32, {BASE_FIELDS},"#
        ))
        .unwrap();
        assert_eq!(without.changed_from, None);
    }

    #[test]
    fn a_table_changed_from_anything_but_a_name_is_rejected() {
        for old in [
            "../shop",
            "shop\"); //",
            "1shop",
            "",
            "sh op",
            "eihwaz_users",
        ] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "bakery", changed_from: {old:?}, pk: id => i32, {BASE_FIELDS},"#
                ),
                false,
            );
        }
        // Without its comma, or not a string.
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "bakery", changed_from: "shop" pk: id => i32, {BASE_FIELDS},"#
            ),
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "bakery", changed_from: shop, pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    // A list field has no column, but a table named after it: it can say
    // what it was called. Column attributes are still refused on it.
    #[test]
    fn a_list_field_can_say_what_it_was_changed_from() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: checkbox [enum(Tag), changed_from: "tags"] },"#,
            true,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: multichoice [enum(Tag), changed_from: "tags"] },"#,
            true,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: checkbox [enum(Tag), changed_from: "../tags"] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: checkbox [enum(Tag), unique] },"#,
            false,
        );
    }

    // On a field too the former name becomes a file name and generated code.
    #[test]
    fn a_field_changed_from_anything_but_a_name_is_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text [changed_from: "label"], },"#,
            true,
        );
        for old in ["../label", "la\"bel", "1label", ""] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "tests", pk: id => i32, {{ name: text [changed_from: {old:?}], }},"#
                ),
                false,
            );
        }
    }

    #[test]
    fn table_name_with_quote_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "tests\"); //", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn table_name_starting_with_digit_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "1tests", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn a_framework_table_name_is_rejected() {
        for table in ["eihwaz_groupes_droits", "eihwaz_users", "eihwaz_x"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"Test, table: "{table}", pk: id => i32, {BASE_FIELDS},"#),
                false,
            );
        }
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "my_eihwaz_notes", pk: id => i32, {BASE_FIELDS},"#),
            true,
        );
    }

    #[test]
    fn table_name_empty_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn table_keyword_typo_gives_clean_error() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, tabel: "tests", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn pk_keyword_typo_gives_clean_error() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", primary: id => i32, { name: text, },"#,
            false,
        );
    }

    #[test]
    fn duplicate_field_names_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text, name: text, },"#,
            false,
        );
    }

    #[test]
    fn field_named_like_pk_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { id: text, },"#,
            false,
        );
    }

    #[test]
    fn duplicate_enum_names_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, enums: {{ Status: [Active], Status: [Inactive], }}, {BASE_FIELDS},"#
            ),
            false,
        );
    }

    #[test]
    fn empty_enum_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, enums: {{ Status: [], }}, {BASE_FIELDS},"#
            ),
            false,
        );
    }

    #[test]
    fn duplicate_enum_variant_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, enums: {{ Status: [Active, Active], }}, {BASE_FIELDS},"#
            ),
            false,
        );
    }

    #[test]
    fn has_many_with_via_and_as_parses() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_many: comment via test_id as user_comments, }},"#
            ),
            true,
        );
    }

    #[test]
    fn has_one_with_via_and_as_parses() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_one: profile via test_id as user_profile, }},"#
            ),
            true,
        );
    }

    #[test]
    fn has_many_without_via_and_as_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_many: comment, }},"#
            ),
            false,
        );
    }

    #[test]
    fn duplicate_relation_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_many: comment via test_id as first, has_many: comment via test_id as second, }},"#
            ),
            false,
        );
    }

    // Two paths through one junction, toward two columns: two relations.
    #[test]
    fn many_to_many_through_one_junction_toward_two_columns_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ many_to_many: tag through test_tag linked tag_id, many_to_many: label through test_tag linked label_id, }},"#
            ),
            true,
        );
    }

    // The same path written twice is refused, the junction named either way.
    #[test]
    fn many_to_many_same_path_twice_rejected() {
        for second in ["test_tag", "TestTag"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ many_to_many: tag through test_tag linked tag_id, many_to_many: tag through {second} linked tag_id, }},"#
                ),
                false,
            );
        }
    }

    // A `many_to_many` has no variant in `Relation`: its `linked` column may
    // bear the name of a `belongs_to` of the model.
    #[test]
    fn many_to_many_does_not_take_a_variant_name() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { tag_id: int [nullable] }, relations: { belongs_to: tag via tag_id [set_null], many_to_many: tag through test_tag linked tag_id, },"#,
            true,
        );
    }

    #[test]
    fn distinct_belongs_to_same_model_different_via_accepted() {
        // two FKs toward the same target model, through different columns —
        // must NOT be flagged as a duplicate relation.
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { created_by: int [required], updated_by: int [required], }, relations: { belongs_to: users via created_by [no_action], belongs_to: users via updated_by [no_action], },"#,
            true,
        );
    }

    #[test]
    fn list_fields_are_kept_apart_from_the_columns() {
        let model = parse_model(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A, B] }, { title: text, tags: checkbox [enum(Tag)], genres: multichoice [enum(Tag)] },"#,
        )
        .unwrap();
        let names = |v: &[FormFieldDecl]| v.iter().map(|f| f.name.to_string()).collect::<Vec<_>>();
        assert_eq!(names(&model.form_fields), ["title"]);
        assert_eq!(model.fields.len(), 1);
        assert_eq!(names(&model.lists), ["tags", "genres"]);
    }

    #[test]
    fn a_list_field_is_not_a_column_for_meta_or_belongs_to() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)] }, meta: { ordering: [tags] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)], title: text [required] }, meta: { indexes: [(tags)] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)] }, relations: { belongs_to: tag via tags [no_action] },"#,
            false,
        );
    }

    #[test]
    fn a_list_field_cannot_hide_a_seaorm_method() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { delete: checkbox [enum(Tag)] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)] },"#,
            true,
        );
    }

    #[test]
    fn a_list_field_name_is_still_unique() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: text, tags: checkbox [enum(Tag)] },"#,
            false,
        );
    }

    #[test]
    fn belongs_to_via_must_be_a_declared_field() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text }, relations: { belongs_to: users via user_id [no_action] },"#,
            false,
        );
    }

    // A row that shares the key of the one it belongs to: one per target.
    #[test]
    fn belongs_to_via_may_be_the_primary_key() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: user_id => Pk, { name: text }, relations: { belongs_to: users via user_id [cascade, cascade] },"#,
            true,
        );
        for actions in ["set_null", "cascade, set_null"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "tests", pk: user_id => Pk, {{ name: text }}, relations: {{ belongs_to: users via user_id [{actions}] }},"#
                ),
                false,
            );
        }
    }

    // Only a `belongs_to` through the key makes it the key of another row.
    #[test]
    fn a_key_is_given_when_a_belongs_to_goes_through_it() {
        for (relation, given) in [
            ("belongs_to: users via user_id [cascade]", true),
            ("belongs_to: users via author_id [cascade]", false),
            ("has_many: posts via user_id as posts", false),
        ] {
            let model: ModelInput = syn::parse_str(&format!(
                r#"Test, table: "tests", pk: user_id => i32, {{ author_id: int [required] }}, relations: {{ {relation} }},"#
            ))
            .unwrap();
            assert_eq!(model.key_is_given(), given, "{relation}");
        }
    }

    // Each column of a `belongs_to` of several is checked like the one of a
    // plain one.
    #[test]
    fn every_column_of_a_belongs_to_is_checked() {
        let parsed = |b: &str, relation: &str| {
            parse_model(&format!(
                r#"Test, table: "tests", pk: id => i32, {{ a: int [nullable], b: int [{b}] }}, relations: {{ {relation} }},"#
            ))
        };
        let refused = |b: &str, relation: &str| parsed(b, relation).err().unwrap().to_string();
        assert_eq!(
            refused("nullable", "belongs_to: t via (a, c) to (x, y) [cascade]"),
            say(error::BELONGS_TO_UNKNOWN_FIELD, &[&"c"])
        );
        let set_null = "belongs_to: t via (a, b) to (x, y) [set_null]";
        assert_eq!(
            refused("required", set_null),
            say(error::BELONGS_TO_SET_NULL_NOT_NULLABLE, &[&"b"])
        );
        assert!(parsed("nullable", set_null).is_ok());
        assert_eq!(
            refused(
                "nullable",
                "belongs_to: t via (a, b) to (x, y) [cascade], has_many: u via t_id as a_b"
            ),
            say(error::RELATION_NAME_TWICE, &[&"a_b"])
        );
        let one_beside =
            "belongs_to: t via (a, b) to (x, y) [cascade], belongs_to: t via a [cascade]";
        assert!(parsed("nullable", one_beside).is_ok());
        for (via, given) in [("(id, a)", true), ("(a, b)", false)] {
            let model = parsed(
                "nullable",
                &format!("belongs_to: t via {via} to (x, y) [cascade]"),
            );
            assert_eq!(model.unwrap().key_is_given(), given, "{via}");
        }
    }

    #[test]
    fn belongs_to_set_null_needs_a_nullable_column() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required] }, relations: { belongs_to: users via user_id [set_null] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required] }, relations: { belongs_to: users via user_id [cascade, set_null] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [nullable] }, relations: { belongs_to: users via user_id [set_null] },"#,
            true,
        );
    }

    #[test]
    fn meta_ordering_unknown_field_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [does_not_exist], }}"#
            ),
            false,
        );
    }

    #[test]
    fn meta_ordering_known_field_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [name], }}"#
            ),
            true,
        );
    }

    #[test]
    fn meta_ordering_on_pk_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [id], }}"#
            ),
            true,
        );
    }

    #[test]
    fn meta_unique_together_unknown_field_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text, }, meta: { unique_together: [(name, ghost)], }"#,
            false,
        );
    }

    #[test]
    fn enums_block_is_read() {
        let m = parse_model(
            r#"Test, table: "tests", pk: id => i32, enums: { A: [X], B: [Y, Z] }, { name: text, },"#,
        )
        .expect("parses");
        assert_eq!(m.enums.len(), 2);
        assert_eq!(m.enums[1].variants.len(), 2);
    }

    #[test]
    fn meta_owner_on_an_unknown_field_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int, }, meta: { owner: ghost }"#,
            false,
        );
    }

    #[test]
    fn a_trailing_comma_after_meta_is_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [id] }},"#
            ),
            true,
        );
    }

    #[test]
    fn meta_owner_not_linked_to_the_users_table_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required], },
               meta: { owner: user_id }"#,
            false,
        );
    }

    #[test]
    fn meta_owner_on_a_declared_field_accepted() {
        let m = parse_model(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required], },
               relations: { belongs_to: eihwaz_users via user_id [no_action], },
               meta: { owner: user_id }"#,
        )
        .expect("owner linked to the users table parses");
        let owner = m.meta.and_then(|meta| meta.owner).map(|o| o.to_string());
        assert_eq!(owner.as_deref(), Some("user_id"));
    }

    /// The column of the primary key, then those of the fields.
    fn columns(src: &str) -> Vec<String> {
        let model = parse_model(src).unwrap();
        let mut columns = vec![model.pk.one().unwrap().column.clone()];
        for (decl, field) in model.form_fields.iter().zip(&model.fields) {
            assert_eq!(decl.column(), field.column);
            assert_eq!(model.column_of(&decl.name), field.column);
            columns.push(field.column.clone());
        }
        columns
    }

    #[test]
    fn a_column_has_the_name_of_its_field_unless_told_otherwise() {
        let model = |columns: &str, attr: &str| {
            format!(
                r#"Guild, table: "guilds", {columns} pk: guild_id => i32, {{ access_type: text, kind: text {attr} }}"#
            )
        };
        assert_eq!(columns(&model("", "")), ["guild_id", "access_type", "kind"]);
        assert_eq!(
            columns(&model("columns: snake_case,", "")),
            ["guild_id", "access_type", "kind"]
        );
        assert_eq!(
            columns(&model("columns: camelCase,", "")),
            ["guildId", "accessType", "kind"]
        );
        // The field's own name wins, with or without `columns:`.
        assert_eq!(
            columns(&model("columns: camelCase,", r#"[column: "a_type"]"#)),
            ["guildId", "accessType", "a_type"]
        );
        assert_eq!(
            columns(&model("", r#"[column: "type"]"#)),
            ["guild_id", "access_type", "type"]
        );
        // After `changed_from:`.
        assert_eq!(
            columns(&model(r#"changed_from: "old", columns: camelCase,"#, "")),
            ["guildId", "accessType", "kind"]
        );
    }

    #[test]
    fn columns_takes_two_cases_only() {
        for case in ["PascalCase", "camel_case", "\"camelCase\""] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"T, table: "t", columns: {case}, pk: id => i32, {BASE_FIELDS}"#),
                false,
            );
        }
    }

    #[test]
    fn two_fields_never_share_a_column() {
        for (columns, fields) in [
            ("", r#"a: text [column: "b"], b: text"#),
            ("", r#"a: text [column: "id"]"#),
            ("columns: camelCase,", "a_b: text, aB: text"),
        ] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"T, table: "t", {columns} pk: id => i32, {{ {fields} }}"#),
                false,
            );
        }
        // Each other's name: two columns still.
        assert_eq!(
            columns(
                r#"T, table: "t", pk: id => i32, { a: text [column: "b"], b: text [column: "a"] }"#
            ),
            ["id", "b", "a"]
        );
    }

    #[test]
    fn a_column_name_is_a_plain_identifier() {
        for name in ["", "1a", "a b", "a\"); //", "../a"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"T, table: "t", pk: id => i32, {{ a: text [column: {name:?}] }}"#),
                false,
            );
        }
    }

    // A list field has no column: `columns:` leaves it alone, `column:` is refused.
    #[test]
    fn a_list_field_has_no_column_to_name() {
        let model = |attr: &str| {
            format!(
                r#"T, table: "t", columns: camelCase, pk: id => i32, enums: {{ E: [A] }}, {{ my_tags: checkbox [enum(E) {attr}] }}"#
            )
        };
        assert_eq!(columns(&model("")), ["id"]);
        assert!(parse_model(&model(r#", column: "tags""#)).is_err());
    }
}
