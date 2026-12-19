use sea_query::{ColumnDef, ForeignKeyCreateStatement};

/// What a table takes or loses when it is rebuilt.
pub(crate) enum Change {
    /// Each column under its new definition.
    Columns(Vec<ColumnDef>),
    /// The column goes, with the rows' values in it.
    WithoutColumn(String),
    WithKey(ForeignKeyCreateStatement),
    WithoutKey(ForeignKeyCreateStatement),
}
