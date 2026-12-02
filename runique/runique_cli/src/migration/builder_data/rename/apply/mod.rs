//! Rename 4: the answer, handed to the orchestrator.
use super::{Rename, validate::RenameChecked};
use crate::migration::data::{
    Order, column::rename::RenameColumn, enum_type::rename::RenameEnumType,
    enum_value::rename::RenameEnumValue, index::rename::RenameIndex, key::rename::RenameKey,
    table::rename::RenameTable,
};

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RenameAnswer(pub Vec<(Order, Rename)>);

impl RenameChecked {
    /// Hands the couples over.
    pub fn apply(self) -> RenameAnswer {
        RenameAnswer(self.0)
    }
}

impl RenameAnswer {
    /// The couples, without their place.
    fn couples(&self) -> impl Iterator<Item = &Rename> {
        self.0.iter().map(|(_, couple)| couple)
    }

    /// The tables renamed.
    pub fn tables(&self) -> Vec<RenameTable> {
        super::tables(self.couples())
    }

    /// The columns renamed.
    pub fn columns(&self) -> Vec<RenameColumn> {
        super::columns(self.couples())
    }

    /// The keys renamed.
    pub fn keys(&self) -> Vec<RenameKey> {
        super::keys(self.couples())
    }

    /// The indexes renamed.
    pub fn indexes(&self) -> Vec<RenameIndex> {
        super::indexes(self.couples())
    }

    /// The enum types renamed.
    pub fn enum_types(&self) -> Vec<RenameEnumType> {
        super::enum_types(self.couples())
    }

    /// The values renamed in the enum `enum_name`.
    pub fn enum_values(&self, enum_name: &str) -> Vec<RenameEnumValue> {
        super::enum_values(self.couples(), enum_name)
    }
}
