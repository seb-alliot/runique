//! A destructive element: what a run would lose, or may lose. One type for
//! every case, each carrying the place it touches.
use std::fmt;

use runique_i18n::{t, tf};

use crate::migration::data::Order;

/// One thing a run does that loses data, or may.
#[derive(Debug, Clone, PartialEq)]
pub enum DestructiveItem {
    /// The table itself is dropped: every row of it is lost.
    DropTable {
        table: String,
    },
    DropColumn {
        table: String,
        column: String,
    },
    DropKey {
        table: String,
        column: String,
        to_table: String,
    },
    /// A `ON DELETE CASCADE` key added to a table that already has rows.
    AddCascadeKey {
        table: String,
        column: String,
        to_table: String,
    },
    ChangeType {
        table: String,
        column: String,
        from: String,
        to: String,
    },
    MakeRequired {
        table: String,
        column: String,
    },
    NarrowLength {
        table: String,
        column: String,
        from: Option<u32>,
        to: Option<u32>,
    },
    NarrowDecimal {
        table: String,
        column: String,
        from: Option<(u32, u32)>,
        to: Option<(u32, u32)>,
    },
    EnterEnum {
        table: String,
        column: String,
        enum_name: String,
        from: String,
    },
    LeaveEnum {
        table: String,
        column: String,
        enum_name: String,
        to: String,
    },
    /// The type of an enum column of a table dropped: it goes with the table,
    /// once no column uses it any more, and stays when the table is set aside.
    DropEnumType {
        table: String,
        enum_name: String,
    },
}

impl DestructiveItem {
    /// The table it touches.
    pub fn table(&self) -> &str {
        match self {
            Self::DropTable { table }
            | Self::DropColumn { table, .. }
            | Self::DropKey { table, .. }
            | Self::AddCascadeKey { table, .. }
            | Self::ChangeType { table, .. }
            | Self::MakeRequired { table, .. }
            | Self::NarrowLength { table, .. }
            | Self::NarrowDecimal { table, .. }
            | Self::EnterEnum { table, .. }
            | Self::LeaveEnum { table, .. }
            | Self::DropEnumType { table, .. } => table,
        }
    }

    /// Its place in a migration, the one of the action it belongs to: in
    /// SQL some run before others.
    pub fn order(&self) -> Order {
        match self {
            Self::DropKey { .. } => Order::DeleteKeys,
            Self::ChangeType { .. }
            | Self::MakeRequired { .. }
            | Self::NarrowLength { .. }
            | Self::NarrowDecimal { .. }
            | Self::EnterEnum { .. }
            | Self::LeaveEnum { .. } => Order::ModifyColumns,
            Self::AddCascadeKey { .. } => Order::CreateKeys,
            Self::DropColumn { .. } => Order::DeleteColumns,
            Self::DropTable { .. } => Order::DeleteTable,
            Self::DropEnumType { .. } => Order::DeleteEnumTypes,
        }
    }
}

/// The line shown to the developer.
impl fmt::Display for DestructiveItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use runique_i18n::keys::cli::makemigrations::{error, label};
        let line = match self {
            Self::DropTable { table } => tf(error::DESTRUCTIVE_DROP_TABLE, &[table]),
            Self::DropColumn { table, column } => {
                tf(error::DESTRUCTIVE_DROP_COLUMN, &[table, column])
            }
            Self::ChangeType {
                table,
                column,
                from,
                to,
            } => tf(error::DESTRUCTIVE_CHANGE_TYPE, &[table, column, from, to]),
            Self::LeaveEnum {
                table, column, to, ..
            } => tf(error::DESTRUCTIVE_LEAVE_ENUM, &[table, column, to]),
            Self::EnterEnum {
                table,
                column,
                from,
                ..
            } => tf(error::DESTRUCTIVE_ENTER_ENUM, &[table, column, from]),
            Self::MakeRequired { table, column } => {
                tf(error::DESTRUCTIVE_MAKE_REQUIRED, &[table, column])
            }
            Self::NarrowLength {
                table,
                column,
                from,
                to,
            } => {
                let len = |l: &Option<u32>| {
                    l.map_or_else(|| t(label::DEFAULT_LENGTH).into_owned(), |n| n.to_string())
                };
                tf(
                    error::DESTRUCTIVE_NARROW_LENGTH,
                    &[table.clone(), column.clone(), len(from), len(to)],
                )
            }
            Self::NarrowDecimal {
                table,
                column,
                from,
                to,
            } => {
                let len = |l: &Option<(u32, u32)>| {
                    l.map_or_else(
                        || t(label::DEFAULT_LENGTH).into_owned(),
                        |(p, s)| format!("({p}, {s})"),
                    )
                };
                tf(
                    error::DESTRUCTIVE_NARROW_DECIMAL,
                    &[table.clone(), column.clone(), len(from), len(to)],
                )
            }
            Self::DropKey {
                table,
                column,
                to_table,
            } => tf(error::DESTRUCTIVE_DROP_KEY, &[table, column, to_table]),
            Self::AddCascadeKey {
                table,
                column,
                to_table,
            } => tf(
                error::DESTRUCTIVE_ADD_CASCADE_KEY,
                &[table, column, to_table],
            ),
            Self::DropEnumType { table, enum_name } => {
                tf(error::DESTRUCTIVE_DROP_ENUM_TYPE, &[table, enum_name])
            }
        };
        f.write_str(&line)
    }
}
