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

    /// The keys renamed, to give each where it points while its migration
    /// runs.
    pub(crate) fn keys_mut(&mut self) -> impl Iterator<Item = &mut RenameKey> {
        self.0.iter_mut().filter_map(|(_, couple)| match couple {
            Rename::Key(renamed) => Some(renamed),
            Rename::Table(_)
            | Rename::Column(_)
            | Rename::Index(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => None,
        })
    }

    /// The couples of the table `table`, under its new name: the file of
    /// that table is written from them.
    pub(crate) fn of_table(&self, table: &str) -> Self {
        let of_table = |couple: &Rename| match couple {
            Rename::Table(found) => found.to == table,
            Rename::Column(found) => found.table == table,
            Rename::Key(found) => found.table == table,
            Rename::Index(found) => found.table == table,
            Rename::EnumType(_) | Rename::EnumValue(_) => false,
        };
        Self(
            self.0
                .iter()
                .filter(|(_, couple)| of_table(couple))
                .cloned()
                .collect(),
        )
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
