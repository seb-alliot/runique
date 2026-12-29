//! What a model has and the snapshots do not.
use crate::migration::{
    data::{
        column::create::CreateColumn, enum_type::create::CreateEnumType,
        enum_value::create::CreateEnumValue, extension::create::CreateExtension,
        index::create::CreateIndex, key::create::CreateKey, table::create::CreateTable,
    },
    utils::{Couple, picked},
};

/// What is created, by its type.
#[derive(Clone, Debug, PartialEq)]
pub enum Create {
    Table(CreateTable),
    Column(CreateColumn),
    Key(CreateKey),
    Index(CreateIndex),
    Extension(CreateExtension),
    EnumType(CreateEnumType),
    EnumValue(CreateEnumValue),
}

impl Couple for Create {
    fn table(&self) -> Option<&str> {
        match self {
            Create::Column(found) => Some(&found.table),
            Create::Key(found) => Some(&found.table),
            Create::Index(found) => Some(&found.table),
            Create::Extension(found) => Some(&found.table),
            Create::Table(_) | Create::EnumType(_) | Create::EnumValue(_) => None,
        }
    }
}

/// The tables among `couples`.
pub(super) fn tables<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateTable> {
    picked(couples, |create| match create {
        Create::Table(found) => Some(found),
        Create::Column(_)
        | Create::Key(_)
        | Create::Index(_)
        | Create::EnumType(_)
        | Create::Extension(_)
        | Create::EnumValue(_) => None,
    })
}

/// The columns among `couples`.
pub(super) fn columns<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateColumn> {
    picked(couples, |create| match create {
        Create::Column(found) => Some(found),
        Create::Table(_)
        | Create::Key(_)
        | Create::Index(_)
        | Create::EnumType(_)
        | Create::Extension(_)
        | Create::EnumValue(_) => None,
    })
}

/// The keys among `couples`.
pub(super) fn keys<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateKey> {
    picked(couples, |create| match create {
        Create::Key(found) => Some(found),
        Create::Table(_)
        | Create::Column(_)
        | Create::Index(_)
        | Create::EnumType(_)
        | Create::Extension(_)
        | Create::EnumValue(_) => None,
    })
}

/// The indexes among `couples`.
pub(super) fn indexes<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateIndex> {
    picked(couples, |create| match create {
        Create::Index(found) => Some(found),
        Create::Table(_)
        | Create::Column(_)
        | Create::Key(_)
        | Create::EnumType(_)
        | Create::Extension(_)
        | Create::EnumValue(_) => None,
    })
}

/// The extensions among `couples`.
pub(super) fn extensions<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateExtension> {
    picked(couples, |create| match create {
        Create::Extension(found) => Some(found),
        Create::Table(_)
        | Create::Column(_)
        | Create::Key(_)
        | Create::Index(_)
        | Create::EnumType(_)
        | Create::EnumValue(_) => None,
    })
}

/// The enum types among `couples`.
pub(super) fn enum_types<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<CreateEnumType> {
    picked(couples, |create| match create {
        Create::EnumType(found) => Some(found),
        Create::Table(_)
        | Create::Column(_)
        | Create::Key(_)
        | Create::Index(_)
        | Create::Extension(_)
        | Create::EnumValue(_) => None,
    })
}

/// The values added to the enum `enum_name` among `couples`.
pub(super) fn enum_values<'a>(
    couples: impl Iterator<Item = &'a Create>,
    enum_name: &str,
) -> Vec<CreateEnumValue> {
    picked(couples, |create| match create {
        Create::EnumValue(found) if found.enum_name == enum_name => Some(found),
        Create::EnumValue(_)
        | Create::Table(_)
        | Create::Column(_)
        | Create::Key(_)
        | Create::Index(_)
        | Create::Extension(_)
        | Create::EnumType(_) => None,
    })
}
