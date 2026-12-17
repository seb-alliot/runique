//! Delete 4: the answer, handed to the orchestrator.
use super::{Delete, validate::DeleteChecked};
use crate::migration::data::{
    Order, column::delete::DeleteColumn, enum_type::delete::DeleteEnumType,
    enum_value::delete::DeleteEnumValue, index::delete::DeleteIndex, key::delete::DeleteKey,
    table::delete::DeleteTable,
};

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeleteAnswer(pub Vec<(Order, Delete)>);

impl DeleteChecked {
    /// Hands the couples over.
    pub fn apply(self) -> DeleteAnswer {
        DeleteAnswer(self.0)
    }
}

impl DeleteAnswer {
    /// The couples, without their place.
    fn couples(&self) -> impl Iterator<Item = &Delete> {
        self.0.iter().map(|(_, couple)| couple)
    }

    /// The tables deleted.
    pub fn tables(&self) -> Vec<DeleteTable> {
        super::tables(self.couples())
    }

    /// The columns deleted.
    pub fn columns(&self) -> Vec<DeleteColumn> {
        super::columns(self.couples())
    }

    /// The keys deleted.
    pub fn keys(&self) -> Vec<DeleteKey> {
        super::keys(self.couples())
    }

    /// The indexes deleted.
    pub fn indexes(&self) -> Vec<DeleteIndex> {
        super::indexes(self.couples())
    }

    /// The enum types that go with the tables deleted.
    pub fn enum_types(&self) -> Vec<DeleteEnumType> {
        super::enum_types(self.couples())
    }

    /// The values merged into another, whatever their enum.
    pub fn merged_values(&self) -> Vec<DeleteEnumValue> {
        super::merged_values(self.couples())
    }

    /// The values removed from the enum `enum_name`.
    pub fn enum_values(&self, enum_name: &str) -> Vec<DeleteEnumValue> {
        super::enum_values(self.couples(), enum_name)
    }
}
