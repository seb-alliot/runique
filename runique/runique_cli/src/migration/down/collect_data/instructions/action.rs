use crate::migration::types::{EnumPlace, ParsedColumn};

/// What a `down` does that says which rows need a value: the names that
/// change, the columns that come back, and the two calls that need one.
/// Each names things as they are when it runs.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::migration::down) enum Action {
    TableCreated {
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
    ColumnRenamed {
        table: String,
        from: String,
        to: String,
    },
    ColumnRequired {
        table: String,
        column: String,
    },
    /// The empty rows take the default of the column, `value` when it is a
    /// text.
    EmptyRowsFilled {
        table: String,
        column: String,
        value: Option<String>,
    },
    EnumTypeRenamed {
        from: String,
        to: String,
    },
    EnumValueRenamed {
        name: String,
        from: String,
        to: String,
        places: Vec<EnumPlace>,
    },
    /// The empty rows need a value.
    ColumnToFill {
        table: String,
        column: ParsedColumn,
    },
    /// The rows on `value` need another one, among `former_values`.
    EnumValueToRemove {
        name: String,
        value: String,
        former_values: Vec<String>,
        places: Vec<EnumPlace>,
    },
}
