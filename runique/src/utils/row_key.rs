//! A row's key as one text: what the admin's addresses, its selections and
//! the history name a row by.
use sea_orm::{ColumnTrait, EntityTrait, Iterable, PrimaryKeyArity, PrimaryKeyToColumn};

use super::PkOf;

/// Between the values of a key of several columns.
const BETWEEN: char = '~';

/// The fields of `E`'s primary key, in its order.
pub(crate) fn key_fields<E: EntityTrait>() -> impl Iterator<Item = &'static str> {
    E::PrimaryKey::iter().map(|key| key.into_column().json_key())
}

/// Whether the primary key of `E` is made of several columns.
pub(crate) fn has_several_keys<E: EntityTrait>() -> bool {
    PkOf::<E>::ARITY > 1
}

/// The key made of `values`, one text per column. A single value is written
/// as it is. Several are joined, each byte a value may not show written `.`
/// and two hexadecimal digits: the text goes in an address or in a list
/// separated by commas, and always reads back.
pub(crate) fn join_key(values: &[String]) -> String {
    if let [only] = values {
        return only.clone();
    }
    let mut text = String::new();
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            text.push(BETWEEN);
        }
        for byte in value.bytes() {
            match shown_as_is(byte) {
                true => text.push(char::from(byte)),
                false => text.push_str(&format!(".{byte:02x}")),
            }
        }
    }
    text
}

fn shown_as_is(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')
}

/// The `count` values [`join_key`] wrote in `text`; `None` when it isn't such
/// a text.
#[cfg(any(feature = "admin", test))]
pub(crate) fn split_key(text: &str, count: usize) -> Option<Vec<String>> {
    if count == 1 {
        return Some(vec![text.to_string()]);
    }
    let values: Vec<String> = text.split(BETWEEN).map(read_value).collect::<Option<_>>()?;
    (values.len() == count).then_some(values)
}

#[cfg(any(feature = "admin", test))]
fn read_value(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut left = text.bytes();
    while let Some(byte) = left.next() {
        if byte == b'.' {
            let digits = [left.next()?, left.next()?];
            let digits = std::str::from_utf8(&digits).ok()?;
            // `from_str_radix` takes a sign, which `join_key` never writes.
            if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            bytes.push(u8::from_str_radix(digits, 16).ok()?);
        } else if shown_as_is(byte) {
            bytes.push(byte);
        } else {
            return None;
        }
    }
    String::from_utf8(bytes).ok()
}

/// The values of the key `text` with the field of each, as its columns are
/// named: what stands for them among an address's parameters.
#[cfg(feature = "admin")]
pub(crate) fn key_values<E: EntityTrait>(text: &str) -> Option<Vec<(&'static str, String)>> {
    let values = split_key(text, <PkOf<E> as PrimaryKeyArity>::ARITY)?;
    Some(key_fields::<E>().zip(values).collect())
}

/// The key of a row read as JSON, under the names of its fields. `None` when
/// a column of the key is missing from it.
#[cfg(feature = "admin")]
pub(crate) fn key_in_row<E: EntityTrait>(row: &serde_json::Value) -> Option<String> {
    use serde_json::Value;

    let values: Vec<String> = key_fields::<E>()
        .map(|name| match row.get(name)? {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    Some(join_key(&values))
}

#[cfg(test)]
#[path = "tests/row_key.rs"]
mod tests;
