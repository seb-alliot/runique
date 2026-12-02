//! The variant `create` of the data builder: what the finds found
//! (`CreateFound`), each couple with its place (`CreatePlaced`), once what
//! the variant refuses is passed (`CreateChecked`), handed to the
//! orchestrator (`CreateAnswer`).
mod apply;
mod collect_data;
mod treat;
pub(crate) mod validate;

pub use apply::CreateAnswer;
pub use collect_data::CreateFound;
pub use treat::CreatePlaced;
pub use validate::CreateChecked;

use crate::migration::data::{
    column::create::CreateColumn, enum_type::create::CreateEnumType,
    enum_value::create::CreateEnumValue, index::create::CreateIndex, key::create::CreateKey,
    table::create::CreateTable,
};

/// What is created, by its type.
#[derive(Clone, Debug, PartialEq)]
pub enum Create {
    Table(CreateTable),
    Column(CreateColumn),
    Key(CreateKey),
    Index(CreateIndex),
    EnumType(CreateEnumType),
    EnumValue(CreateEnumValue),
}

/// The tables among `couples`.
fn tables<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateTable> {
    couples
        .filter_map(|create| match create {
            Create::Table(found) => Some(found.clone()),
            Create::Column(_)
            | Create::Key(_)
            | Create::Index(_)
            | Create::EnumType(_)
            | Create::EnumValue(_) => None,
        })
        .collect()
}

/// The columns among `couples`.
fn columns<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateColumn> {
    couples
        .filter_map(|create| match create {
            Create::Column(found) => Some(found.clone()),
            Create::Table(_)
            | Create::Key(_)
            | Create::Index(_)
            | Create::EnumType(_)
            | Create::EnumValue(_) => None,
        })
        .collect()
}

/// The keys among `couples`.
fn keys<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateKey> {
    couples
        .filter_map(|create| match create {
            Create::Key(found) => Some(found.clone()),
            Create::Table(_)
            | Create::Column(_)
            | Create::Index(_)
            | Create::EnumType(_)
            | Create::EnumValue(_) => None,
        })
        .collect()
}

/// The indexes among `couples`.
fn indexes<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateIndex> {
    couples
        .filter_map(|create| match create {
            Create::Index(found) => Some(found.clone()),
            Create::Table(_)
            | Create::Column(_)
            | Create::Key(_)
            | Create::EnumType(_)
            | Create::EnumValue(_) => None,
        })
        .collect()
}

/// The enum types among `couples`.
fn enum_types<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateEnumType> {
    couples
        .filter_map(|create| match create {
            Create::EnumType(found) => Some(found.clone()),
            Create::Table(_)
            | Create::Column(_)
            | Create::Key(_)
            | Create::Index(_)
            | Create::EnumValue(_) => None,
        })
        .collect()
}

/// The values added to the enum `enum_name` among `couples`.
fn enum_values<'a>(
    couples: impl Iterator<Item = &'a Create>,
    enum_name: &str,
) -> Vec<CreateEnumValue> {
    couples
        .filter_map(|create| match create {
            Create::EnumValue(found) if found.enum_name == enum_name => Some(found.clone()),
            Create::EnumValue(_)
            | Create::Table(_)
            | Create::Column(_)
            | Create::Key(_)
            | Create::Index(_)
            | Create::EnumType(_) => None,
        })
        .collect()
}
