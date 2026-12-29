//! What the snapshots have and no model declares any more.
use crate::migration::{
    data::{
        column::delete::DeleteColumn, enum_type::delete::DeleteEnumType,
        enum_value::delete::DeleteEnumValue, index::delete::DeleteIndex, key::delete::DeleteKey,
        table::delete::DeleteTable,
    },
    utils::{Couple, picked},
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

impl Couple for Delete {
    fn table(&self) -> Option<&str> {
        match self {
            Delete::Column(found) => Some(&found.table),
            Delete::Key(found) => Some(&found.table),
            Delete::Index(found) => Some(&found.table),
            Delete::Table(_) | Delete::EnumType(_) | Delete::EnumValue(_) => None,
        }
    }
}

/// The tables among `couples`.
pub(super) fn tables<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteTable> {
    picked(couples, |delete| match delete {
        Delete::Table(found) => Some(found),
        Delete::Column(_)
        | Delete::Key(_)
        | Delete::Index(_)
        | Delete::EnumType(_)
        | Delete::EnumValue(_) => None,
    })
}

/// The columns among `couples`.
pub(super) fn columns<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteColumn> {
    picked(couples, |delete| match delete {
        Delete::Column(found) => Some(found),
        Delete::Table(_)
        | Delete::Key(_)
        | Delete::Index(_)
        | Delete::EnumType(_)
        | Delete::EnumValue(_) => None,
    })
}

/// The keys among `couples`.
pub(super) fn keys<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteKey> {
    picked(couples, |delete| match delete {
        Delete::Key(found) => Some(found),
        Delete::Table(_)
        | Delete::Column(_)
        | Delete::Index(_)
        | Delete::EnumType(_)
        | Delete::EnumValue(_) => None,
    })
}

/// The indexes among `couples`.
pub(super) fn indexes<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteIndex> {
    picked(couples, |delete| match delete {
        Delete::Index(found) => Some(found),
        Delete::Table(_)
        | Delete::Column(_)
        | Delete::Key(_)
        | Delete::EnumType(_)
        | Delete::EnumValue(_) => None,
    })
}

/// The enum types among `couples`.
pub(super) fn enum_types<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteEnumType> {
    picked(couples, |delete| match delete {
        Delete::EnumType(found) => Some(found),
        Delete::Table(_)
        | Delete::Column(_)
        | Delete::Key(_)
        | Delete::Index(_)
        | Delete::EnumValue(_) => None,
    })
}

/// The values merged into another among `couples`, whatever their enum.
pub(super) fn merged_values<'a>(couples: impl Iterator<Item = &'a Delete>) -> Vec<DeleteEnumValue> {
    picked(couples, |delete| match delete {
        Delete::EnumValue(found) if found.change_to.is_some() => Some(found),
        Delete::EnumValue(_)
        | Delete::Table(_)
        | Delete::Column(_)
        | Delete::Key(_)
        | Delete::Index(_)
        | Delete::EnumType(_) => None,
    })
}

/// The values removed from the enum `enum_name` among `couples`.
pub(super) fn enum_values<'a>(
    couples: impl Iterator<Item = &'a Delete>,
    enum_name: &str,
) -> Vec<DeleteEnumValue> {
    picked(couples, |delete| match delete {
        Delete::EnumValue(found) if found.enum_name == enum_name => Some(found),
        Delete::EnumValue(_)
        | Delete::Table(_)
        | Delete::Column(_)
        | Delete::Key(_)
        | Delete::Index(_)
        | Delete::EnumType(_) => None,
    })
}
