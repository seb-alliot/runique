//! What comes before the fields: the name, the table, the key, the options.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, LitStr, Result, Token,
    parse::{Parse, ParseStream},
};

use super::column_case::ColumnCase;
use crate::{ast::KeyDef, message::say, parser::sql_identifier::validate_sql_identifier};

/// `ModelName, table: "...", pk: name => type,` (or `pk: (field, field),`): the three always-present,
/// always-in-order header fields, and the optional `changed_from:` and
/// `columns:` between `table:` and `pk:`.
pub(in crate::parser) struct ModelHeader {
    pub(super) name: Ident,
    pub(super) table: LitStr,
    pub(super) changed_from: Option<String>,
    pub(super) columns: Option<ColumnCase>,
    pub(super) pk: KeyDef,
}

pub(in crate::parser) fn parse_header(input: ParseStream) -> Result<ModelHeader> {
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
    validate_sql_identifier(&table, error::INVALID_TABLE_NAME)?;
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
        validate_sql_identifier(&old, error::INVALID_CHANGED_FROM)?;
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
