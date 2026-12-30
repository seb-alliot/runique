//! What stays under its name and changes.
use super::{UpdateAnswer, UpdateFound};
use crate::migration::{
    data::{column::update::UpdateColumn, enum_column::update::UpdateEnumColumn},
    utils::couples,
};

couples! {
    /// What is redefined, by its type.
    pub enum Update read from [UpdateFound, UpdateAnswer] {
        in_table {
            /// The columns redefined.
            Column(UpdateColumn) => columns,
            /// The columns that enter an enum or leave it.
            EnumColumn(UpdateEnumColumn) => enum_columns,
        }
    }
}
