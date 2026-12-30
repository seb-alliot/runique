//! What the snapshots have and no model declares any more.
use super::{DeleteAnswer, DeleteFound};
use crate::migration::{
    data::{
        column::delete::DeleteColumn, enum_type::delete::DeleteEnumType,
        enum_value::delete::DeleteEnumValue, index::delete::DeleteIndex, key::delete::DeleteKey,
        table::delete::DeleteTable,
    },
    utils::couples,
};

couples! {
    /// What is deleted, by its type.
    pub enum Delete read from [DeleteFound, DeleteAnswer] {
        whole {
            /// The tables deleted.
            Table(DeleteTable) => tables,
            /// The enum types that go with the tables deleted.
            EnumType(DeleteEnumType) => enum_types,
        }
        in_table {
            /// The columns deleted.
            Column(DeleteColumn) => columns,
            /// The keys deleted.
            Key(DeleteKey) => keys,
            /// The indexes deleted.
            Index(DeleteIndex) => indexes,
        }
        in_enum {
            /// The values removed from the enum `enum_name`.
            EnumValue(DeleteEnumValue) => enum_values,
        }
    }
}
