//! Create 4: the answer, handed to the orchestrator.
use super::{Create, validate::CreateChecked};
use crate::migration::data::{
    Order, column::create::CreateColumn, enum_type::create::CreateEnumType,
    enum_value::create::CreateEnumValue, index::create::CreateIndex, key::create::CreateKey,
    table::create::CreateTable,
};

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CreateAnswer(pub Vec<(Order, Create)>);

impl CreateChecked {
    /// Hands the couples over.
    pub fn apply(self) -> CreateAnswer {
        CreateAnswer(self.0)
    }
}

impl CreateAnswer {
    /// The couples, without their place.
    fn couples(&self) -> impl Iterator<Item = &Create> {
        self.0.iter().map(|(_, couple)| couple)
    }

    /// The couples of the table `table` that stays: its columns, keys and
    /// indexes, what the file that changes it is written from.
    pub(crate) fn of_table(&self, table: &str) -> Self {
        let of_table = |couple: &Create| match couple {
            Create::Column(found) => found.table == table,
            Create::Key(found) => found.table == table,
            Create::Index(found) => found.table == table,
            Create::Table(_) | Create::EnumType(_) | Create::EnumValue(_) => false,
        };
        Self(
            self.0
                .iter()
                .filter(|(_, couple)| of_table(couple))
                .cloned()
                .collect(),
        )
    }

    /// The tables created.
    pub fn tables(&self) -> Vec<CreateTable> {
        super::tables(self.couples())
    }

    /// The columns created.
    pub fn columns(&self) -> Vec<CreateColumn> {
        super::columns(self.couples())
    }

    /// The keys created.
    pub fn keys(&self) -> Vec<CreateKey> {
        super::keys(self.couples())
    }

    /// The indexes created.
    pub fn indexes(&self) -> Vec<CreateIndex> {
        super::indexes(self.couples())
    }

    /// The enum types created.
    pub fn enum_types(&self) -> Vec<CreateEnumType> {
        super::enum_types(self.couples())
    }

    /// The values added to the enum `enum_name`.
    pub fn enum_values(&self, enum_name: &str) -> Vec<CreateEnumValue> {
        super::enum_values(self.couples(), enum_name)
    }
}
