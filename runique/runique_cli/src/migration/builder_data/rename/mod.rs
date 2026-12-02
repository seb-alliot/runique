//! The variant `rename` of the data builder. It comes first: what a rename
//! names is neither created nor deleted, and the other variants receive
//! what it found. What the finds found (`RenameFound`), each couple with
//! its place (`RenamePlaced`), once what the variant refuses is passed
//! (`RenameChecked`), handed to the orchestrator (`RenameAnswer`).
mod apply;
mod collect_data;
mod treat;
pub(crate) mod validate;

pub use apply::RenameAnswer;
pub use collect_data::RenameFound;
pub use treat::RenamePlaced;
pub use validate::RenameChecked;

use crate::migration::data::{
    column::rename::RenameColumn, enum_type::rename::RenameEnumType,
    enum_value::rename::RenameEnumValue, index::rename::RenameIndex, key::rename::RenameKey,
    table::rename::RenameTable,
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

/// The tables among `couples`.
fn tables<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameTable> {
    couples
        .filter_map(|rename| match rename {
            Rename::Table(found) => Some(found.clone()),
            Rename::Column(_)
            | Rename::Key(_)
            | Rename::Index(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => None,
        })
        .collect()
}

/// The columns among `couples`.
fn columns<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameColumn> {
    couples
        .filter_map(|rename| match rename {
            Rename::Column(found) => Some(found.clone()),
            Rename::Table(_)
            | Rename::Key(_)
            | Rename::Index(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => None,
        })
        .collect()
}

/// The keys among `couples`.
fn keys<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameKey> {
    couples
        .filter_map(|rename| match rename {
            Rename::Key(found) => Some(found.clone()),
            Rename::Table(_)
            | Rename::Column(_)
            | Rename::Index(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => None,
        })
        .collect()
}

/// The indexes among `couples`.
fn indexes<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameIndex> {
    couples
        .filter_map(|rename| match rename {
            Rename::Index(found) => Some(found.clone()),
            Rename::Table(_)
            | Rename::Column(_)
            | Rename::Key(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => None,
        })
        .collect()
}

/// The enum types among `couples`.
fn enum_types<'a>(couples: impl Iterator<Item = &'a Rename>) -> Vec<RenameEnumType> {
    couples
        .filter_map(|rename| match rename {
            Rename::EnumType(found) => Some(found.clone()),
            Rename::Table(_)
            | Rename::Column(_)
            | Rename::Key(_)
            | Rename::Index(_)
            | Rename::EnumValue(_) => None,
        })
        .collect()
}

/// The values renamed in the enum `enum_name` among `couples`.
fn enum_values<'a>(
    couples: impl Iterator<Item = &'a Rename>,
    enum_name: &str,
) -> Vec<RenameEnumValue> {
    couples
        .filter_map(|rename| match rename {
            Rename::EnumValue(found) if found.enum_name == enum_name => Some(found.clone()),
            Rename::EnumValue(_)
            | Rename::Table(_)
            | Rename::Column(_)
            | Rename::Key(_)
            | Rename::Index(_)
            | Rename::EnumType(_) => None,
        })
        .collect()
}
