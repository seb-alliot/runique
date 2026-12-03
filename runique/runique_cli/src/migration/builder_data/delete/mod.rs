//! The variant `delete` of the data builder: what the finds found
//! (`DeleteFound`), each couple with its place (`DeletePlaced`), once what
//! the variant refuses is passed (`DeleteChecked`), handed to the
//! orchestrator (`DeleteAnswer`).
mod apply;
mod collect_data;
mod treat;
mod validate;

pub use apply::DeleteAnswer;
pub use collect_data::DeleteFound;
pub use treat::DeletePlaced;
pub use validate::DeleteChecked;

use crate::migration::data::{
    column::delete::DeleteColumn, enum_type::delete::DeleteEnumType,
    enum_value::delete::DeleteEnumValue, index::delete::DeleteIndex, key::delete::DeleteKey,
    table::delete::DeleteTable,
};

/// What is deleted, by its type.
#[derive(Clone, Debug, PartialEq)]
pub enum Delete {
    Table(DeleteTable),
    Column(DeleteColumn),
    Key(DeleteKey),
    Index(DeleteIndex),
    EnumType(DeleteEnumType),
    EnumValue(DeleteEnumValue),
}

/// The tables among `couples`.
fn tables<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteTable> {
    couples
        .filter_map(|delete| match delete {
            Delete::Table(found) => Some(found.clone()),
            Delete::Column(_)
            | Delete::Key(_)
            | Delete::Index(_)
            | Delete::EnumType(_)
            | Delete::EnumValue(_) => None,
        })
        .collect()
}

/// The columns among `couples`.
fn columns<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteColumn> {
    couples
        .filter_map(|delete| match delete {
            Delete::Column(found) => Some(found.clone()),
            Delete::Table(_)
            | Delete::Key(_)
            | Delete::Index(_)
            | Delete::EnumType(_)
            | Delete::EnumValue(_) => None,
        })
        .collect()
}

/// The keys among `couples`.
fn keys<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteKey> {
    couples
        .filter_map(|delete| match delete {
            Delete::Key(found) => Some(found.clone()),
            Delete::Table(_)
            | Delete::Column(_)
            | Delete::Index(_)
            | Delete::EnumType(_)
            | Delete::EnumValue(_) => None,
        })
        .collect()
}

/// The indexes among `couples`.
fn indexes<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteIndex> {
    couples
        .filter_map(|delete| match delete {
            Delete::Index(found) => Some(found.clone()),
            Delete::Table(_)
            | Delete::Column(_)
            | Delete::Key(_)
            | Delete::EnumType(_)
            | Delete::EnumValue(_) => None,
        })
        .collect()
}

/// The enum types among `couples`.
fn enum_types<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteEnumType> {
    couples
        .filter_map(|delete| match delete {
            Delete::EnumType(found) => Some(found.clone()),
            Delete::Table(_)
            | Delete::Column(_)
            | Delete::Key(_)
            | Delete::Index(_)
            | Delete::EnumValue(_) => None,
        })
        .collect()
}

/// The values removed from the enum `enum_name` among `couples`.
fn enum_values<'a>(
    couples: impl Iterator<Item = &'a Delete>,
    enum_name: &str,
) -> Vec<DeleteEnumValue> {
    couples
        .filter_map(|delete| match delete {
            Delete::EnumValue(found) if found.enum_name == enum_name => Some(found.clone()),
            Delete::EnumValue(_)
            | Delete::Table(_)
            | Delete::Column(_)
            | Delete::Key(_)
            | Delete::Index(_)
            | Delete::EnumType(_) => None,
        })
        .collect()
}
