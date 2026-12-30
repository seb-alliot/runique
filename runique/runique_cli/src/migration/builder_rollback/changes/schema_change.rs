use crate::migration::types::{ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema};

/// One change a migration makes to a table or to an enum. It names things
/// as they are when it runs. What a migration only does to the rows is not
/// here.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SchemaChange {
    TableCreated(ParsedSchema),
    TableDropped {
        table: String,
    },
    TableRenamed {
        from: String,
        to: String,
    },
    ColumnAdded {
        table: String,
        column: ParsedColumn,
    },
    ColumnDropped {
        table: String,
        column: String,
    },
    ColumnRenamed {
        table: String,
        from: String,
        to: String,
    },
    /// `column` is the whole definition.
    ColumnRedefined {
        table: String,
        column: ParsedColumn,
    },
    /// The migrations of Runique 4.0 give a column its type, and say whether
    /// it takes nulls (`nullable`) only when that changes.
    ColumnRetyped {
        table: String,
        column: ParsedColumn,
        nullable: Option<bool>,
    },
    IndexCreated {
        table: String,
        index: ParsedIndex,
    },
    IndexDropped {
        table: String,
        name: String,
    },
    KeyAdded {
        table: String,
        key: ParsedFk,
    },
    KeyRemoved {
        table: String,
        name: String,
    },
    KeyRenamed {
        table: String,
        from: String,
        key: ParsedFk,
    },
    ExtensionCreated {
        name: String,
    },
    EnumCreated {
        name: String,
        values: Vec<String>,
    },
    EnumDropped {
        name: String,
    },
    EnumRenamed {
        from: String,
        to: String,
    },
    EnumValueAdded {
        name: String,
        value: String,
    },
    EnumValueRemoved {
        name: String,
        value: String,
    },
    EnumValueMerged {
        name: String,
        value: String,
        to: String,
    },
    EnumValueRenamed {
        name: String,
        from: String,
        to: String,
    },
}
