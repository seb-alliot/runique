//! A row's key as one text: what the admin's addresses, its selections and
//! the history name a row by.
use crate::{auth::gate::PkOf, forms::data::column_value::column_value};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, Iterable, PrimaryKeyArity, PrimaryKeyToColumn,
    PrimaryKeyTrait, sea_query::FromValueTuple,
};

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
fn split_key(text: &str, count: usize) -> Option<Vec<String>> {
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

/// The key of `E` whose columns hold `values`, each read as its column does.
/// `None` when there isn't one value per column, or one doesn't read.
pub(crate) fn key_of_values<E: EntityTrait>(values: &[String]) -> Option<PkOf<E>> {
    if values.len() != <PkOf<E> as PrimaryKeyArity>::ARITY {
        return None;
    }
    let mut row = <E::ActiveModel as ActiveModelTrait>::default();
    for (key, text) in E::PrimaryKey::iter().zip(values) {
        let column = key.into_column();
        let value = column_value(column.def().get_column_type(), text).ok()?;
        row.try_set(column, value).ok()?;
    }
    // Set above in the types of the entity's own fields: the tuple reads back.
    row.get_primary_key_value()
        .map(<<E::PrimaryKey as PrimaryKeyTrait>::ValueType as FromValueTuple>::from_value_tuple)
}

/// The key [`join_key`] wrote in `text`.
#[cfg(feature = "admin")]
pub(crate) fn read_key<E: EntityTrait>(text: &str) -> Option<PkOf<E>> {
    key_of_values::<E>(&split_key(text, <PkOf<E> as PrimaryKeyArity>::ARITY)?)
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
mod tests {
    use super::*;

    fn texts(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn a_key_of_one_column_is_its_value() {
        for value in ["7", "a~b.c", "été, 1/2", ""] {
            assert_eq!(join_key(&texts(&[value])), value);
            assert_eq!(split_key(value, 1), Some(texts(&[value])));
        }
    }

    #[test]
    fn a_key_of_several_columns_reads_back_whatever_they_hold() {
        for values in [
            texts(&["111", "2026-12-20"]),
            texts(&["", ""]),
            texts(&["a~b", "c.d"]),
            texts(&["été, 1/2", "..", "?x=1#y%20"]),
        ] {
            let text = join_key(&values);
            assert_eq!(split_key(&text, values.len()), Some(values));
        }
        assert_eq!(join_key(&texts(&["111", "2026-12-20"])), "111~2026-12-20");
        assert_eq!(join_key(&texts(&["a,b", "/"])), "a.2cb~.2f");
    }

    #[test]
    fn a_text_that_is_no_key_reads_as_none() {
        for text in ["111", "1~2~3", "1~.2", "1~.zz", "1~.+f", "1~a b", "1~.ff"] {
            assert_eq!(split_key(text, 2), None, "{text}");
        }
    }
}
