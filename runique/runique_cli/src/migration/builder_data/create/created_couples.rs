//! What a model has and the snapshots do not.
use super::{CreateAnswer, CreateFound};
use crate::migration::{
    data::{
        column::create::CreateColumn, enum_type::create::CreateEnumType,
        enum_value::create::CreateEnumValue, extension::create::CreateExtension,
        index::create::CreateIndex, key::create::CreateKey, table::create::CreateTable,
    },
    utils::couples,
};

couples! {
    /// What is created, by its type.
    pub enum Create read from [CreateFound, CreateAnswer] {
        whole {
            /// The tables created.
            Table(CreateTable) => tables,
            /// The enum types created.
            EnumType(CreateEnumType) => enum_types,
        }
        in_table {
            /// The columns created.
            Column(CreateColumn) => columns,
            /// The keys created.
            Key(CreateKey) => keys,
            /// The indexes created.
            Index(CreateIndex) => indexes,
            /// The extensions created.
            Extension(CreateExtension) => extensions,
        }
        in_enum {
            /// The values added to the enum `enum_name`.
            EnumValue(CreateEnumValue) => enum_values,
        }
    }
}
