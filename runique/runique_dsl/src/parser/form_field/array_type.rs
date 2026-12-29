//! `array(...)`: the type of its values and its default.
use runique_i18n::keys::crates::dsl::error;
use syn::{
    Ident, LitStr, Result, Token,
    parse::{Parse, ParseStream},
};

use crate::{array_literal, ast::FormFieldType, message::say};

/// `(text)`, `(i32)`, `(timestamp)` or `(Name)`, after `array`, with the enum
/// it names. An enum is told from a type by its capital letter, as Rust writes
/// them.
pub(super) fn parse_array_type(
    name: &Ident,
    input: ParseStream,
) -> Result<(FormFieldType, Option<Ident>)> {
    let content;
    syn::parenthesized!(content in input);
    let item: Ident = content.parse()?;
    if !content.is_empty() {
        return Err(content.error(say(error::UNKNOWN_ARRAY_TYPE, &[&content, name])));
    }
    match item.to_string().as_str() {
        "text" => Ok((FormFieldType::TextArray, None)),
        "i32" => Ok((FormFieldType::IntArray, None)),
        "timestamp" => Ok((FormFieldType::TimestampArray, None)),
        other if other.starts_with(char::is_uppercase) => {
            Ok((FormFieldType::EnumArray, Some(item)))
        }
        other => Err(syn::Error::new(
            item.span(),
            say(error::UNKNOWN_ARRAY_TYPE, &[&other, name]),
        )),
    }
}

/// `["a", "b"]` or `[1, 2]`, after `default:`, as the text PostgreSQL reads an
/// array from: `{"a","b"}`, `{1,2}`. A date is given as a text, as in the
/// default of a `timestamp`.
pub(super) fn parse_array_default(
    name: &Ident,
    kind: FormFieldType,
    input: ParseStream,
) -> Result<syn::Lit> {
    let content;
    let brackets = syn::bracketed!(content in input);
    let values = content.parse_terminated(syn::Lit::parse, Token![,])?;
    let written = values
        .iter()
        .map(|value| match (kind, value) {
            (
                FormFieldType::TextArray | FormFieldType::TimestampArray | FormFieldType::EnumArray,
                syn::Lit::Str(text),
            ) => Ok(array_literal::quoted(&text.value())),
            (FormFieldType::IntArray, syn::Lit::Int(number)) => {
                Ok(number.base10_parse::<i32>()?.to_string())
            }
            _ => Err(syn::Error::new(
                value.span(),
                say(error::DEFAULT_TYPE_MISMATCH, &[&"array", name]),
            )),
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(syn::Lit::Str(LitStr::new(
        &format!("{{{}}}", written.join(",")),
        brackets.span.join(),
    )))
}
