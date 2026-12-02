//! Update 4: the answer, handed to the orchestrator.
use super::{Update, validate::UpdateChecked};
use crate::migration::{
    data::{Order, column::update::UpdateColumn, enum_column::update::UpdateEnumColumn},
    types::ParsedColumn,
};

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateAnswer(pub Vec<(Order, Update)>);

impl UpdateChecked {
    /// Hands the couples over.
    pub fn apply(self) -> UpdateAnswer {
        UpdateAnswer(self.couples)
    }
}

impl UpdateAnswer {
    /// The couples, without their place.
    fn couples(&self) -> impl Iterator<Item = &Update> {
        self.0.iter().map(|(_, couple)| couple)
    }

    /// The columns redefined.
    pub fn columns(&self) -> Vec<UpdateColumn> {
        super::columns(self.couples())
    }

    /// The columns that enter an enum or leave it.
    pub fn enum_columns(&self) -> Vec<UpdateEnumColumn> {
        super::enum_columns(self.couples())
    }

    /// Every column of `table` in the answer, as it was and as it is.
    pub(crate) fn modified(&self, table: &str) -> Vec<(ParsedColumn, ParsedColumn)> {
        super::modified(self.couples(), table)
    }
}
