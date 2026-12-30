//! What changes its name, the former one beside the new one.
use super::{RenameAnswer, RenameFound, RenamePlaced};
use crate::migration::{
    data::{
        column::rename::RenameColumn, enum_type::rename::RenameEnumType,
        enum_value::rename::RenameEnumValue, index::rename::RenameIndex, key::rename::RenameKey,
        table::rename::RenameTable,
    },
    utils::couples,
};

couples! {
    /// What is renamed, by its type.
    pub enum Rename read from [RenameFound, RenamePlaced, RenameAnswer] {
        whole {
            /// The tables renamed.
            Table(RenameTable) => tables,
            /// The enum types renamed.
            EnumType(RenameEnumType) => enum_types,
        }
        in_table {
            /// The columns renamed.
            Column(RenameColumn) => columns,
            /// The keys renamed.
            Key(RenameKey) => keys,
            /// The indexes renamed.
            Index(RenameIndex) => indexes,
        }
        in_enum {
            /// The values renamed in the enum `enum_name`.
            EnumValue(RenameEnumValue) => enum_values,
        }
    }
}
