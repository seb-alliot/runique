//! What changes its name, the former one beside the new one.
use crate::migration::{
    data::{
        column::rename::RenameColumn, enum_type::rename::RenameEnumType,
        enum_value::rename::RenameEnumValue, index::rename::RenameIndex, key::rename::RenameKey,
        table::rename::RenameTable,
    },
    utils::{Couple, picked},
};

/// What is renamed, by its type.
#[derive(Clone, Debug, PartialEq)]
pub enum Rename {
    Table(RenameTable),
    Column(RenameColumn),
    Key(RenameKey),
    Index(RenameIndex),
    EnumType(RenameEnumType),
    EnumValue(RenameEnumValue),
}

impl Couple for Rename {
    fn table(&self) -> Option<&str> {
        match self {
            Rename::Column(found) => Some(&found.table),
            Rename::Key(found) => Some(&found.table),
            Rename::Index(found) => Some(&found.table),
            Rename::Table(_) | Rename::EnumType(_) | Rename::EnumValue(_) => None,
        }
    }
}

/// The tables among `couples`.
pub(super) fn tables<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameTable> {
    picked(couples, |rename| match rename {
        Rename::Table(found) => Some(found),
        Rename::Column(_)
        | Rename::Key(_)
        | Rename::Index(_)
        | Rename::EnumType(_)
        | Rename::EnumValue(_) => None,
    })
}

/// The columns among `couples`.
pub(super) fn columns<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameColumn> {
    picked(couples, |rename| match rename {
        Rename::Column(found) => Some(found),
        Rename::Table(_)
        | Rename::Key(_)
        | Rename::Index(_)
        | Rename::EnumType(_)
        | Rename::EnumValue(_) => None,
    })
}

/// The keys among `couples`.
pub(super) fn keys<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameKey> {
    picked(couples, |rename| match rename {
        Rename::Key(found) => Some(found),
        Rename::Table(_)
        | Rename::Column(_)
        | Rename::Index(_)
        | Rename::EnumType(_)
        | Rename::EnumValue(_) => None,
    })
}

/// The indexes among `couples`.
pub(super) fn indexes<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameIndex> {
    picked(couples, |rename| match rename {
        Rename::Index(found) => Some(found),
        Rename::Table(_)
        | Rename::Column(_)
        | Rename::Key(_)
        | Rename::EnumType(_)
        | Rename::EnumValue(_) => None,
    })
}

/// The enum types among `couples`.
pub(super) fn enum_types<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameEnumType> {
    picked(couples, |rename| match rename {
        Rename::EnumType(found) => Some(found),
        Rename::Table(_)
        | Rename::Column(_)
        | Rename::Key(_)
        | Rename::Index(_)
        | Rename::EnumValue(_) => None,
    })
}

/// The values renamed in the enum `enum_name` among `couples`.
pub(super) fn enum_values<'a>(
    couples: impl Iterator<Item = &'a Rename>,
    enum_name: &str,
) -> Vec<RenameEnumValue> {
    picked(couples, |rename| match rename {
        Rename::EnumValue(found) if found.enum_name == enum_name => Some(found),
        Rename::EnumValue(_)
        | Rename::Table(_)
        | Rename::Column(_)
        | Rename::Key(_)
        | Rename::Index(_)
        | Rename::EnumType(_) => None,
    })
}
