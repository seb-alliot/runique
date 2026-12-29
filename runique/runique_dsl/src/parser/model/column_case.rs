//! `columns: camelCase`: how the columns are written in the database.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, Result,
    parse::{Parse, ParseStream},
};

use crate::{
    message::say,
    transform_name::{camel_case, snake_case},
};

/// `columns:`, how the columns of a model are written from its fields.
#[derive(Clone, Copy)]
pub(in crate::parser) enum ColumnCase {
    Camel,
    Snake,
}

impl ColumnCase {
    pub(super) fn column(self, field: &Ident) -> String {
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
