//! Destructive changes: what a run would lose, or may lose. Each case is
//! found by its own function, in the folder of its action (`create`,
//! `delete`, `modify`); here are the types and what puts the cases together.
use super::{
    cascade_key, column, column_decimal, column_length, column_required, column_type, key, table,
};
use crate::migration::types::Changes;
use runique_i18n::{t, tf};
use std::fmt;

/// One thing a run does that loses data, or may: refused without `--force`.
/// A dropped table is one of them, with the dropped columns and the rest.
#[derive(Debug, Clone, PartialEq)]
pub struct Destructive {
    pub table: String,
    pub item: DestructiveItem,
}

/// What is done to the table of a [`Destructive`].
#[derive(Debug, Clone, PartialEq)]
pub enum DestructiveItem {
    /// The table itself is dropped: every row of it is lost.
    DropTable,
    DropColumn {
        column: String,
    },
    ChangeType {
        column: String,
        from: String,
        to: String,
    },
    LeaveEnum {
        column: String,
        to: String,
    },
    EnterEnum {
        column: String,
        from: String,
    },
    MakeRequired {
        column: String,
    },
    NarrowLength {
        column: String,
        from: Option<u32>,
        to: Option<u32>,
    },
    NarrowDecimal {
        column: String,
        from: Option<(u32, u32)>,
        to: Option<(u32, u32)>,
    },
    DropKey {
        column: String,
        to_table: String,
    },
    /// A `ON DELETE CASCADE` key added to a table that already has rows.
    AddCascadeKey {
        column: String,
        to_table: String,
    },
}

/// The line shown to the developer.
impl fmt::Display for Destructive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use runique_i18n::keys::cli::makemigrations::{error, label};
        let table = &self.table;
        let line = match &self.item {
            DestructiveItem::DropTable => tf(error::DESTRUCTIVE_DROP_TABLE, &[table]),
            DestructiveItem::DropColumn { column } => {
                tf(error::DESTRUCTIVE_DROP_COLUMN, &[table, column])
            }
            DestructiveItem::ChangeType { column, from, to } => {
                tf(error::DESTRUCTIVE_CHANGE_TYPE, &[table, column, from, to])
            }
            DestructiveItem::LeaveEnum { column, to } => {
                tf(error::DESTRUCTIVE_LEAVE_ENUM, &[table, column, to])
            }
            DestructiveItem::EnterEnum { column, from } => {
                tf(error::DESTRUCTIVE_ENTER_ENUM, &[table, column, from])
            }
            DestructiveItem::MakeRequired { column } => {
                tf(error::DESTRUCTIVE_MAKE_REQUIRED, &[table, column])
            }
            DestructiveItem::NarrowLength { column, from, to } => {
                let len = |l: &Option<u32>| {
                    l.map_or_else(|| t(label::DEFAULT_LENGTH).into_owned(), |n| n.to_string())
                };
                tf(
                    error::DESTRUCTIVE_NARROW_LENGTH,
                    &[table.clone(), column.clone(), len(from), len(to)],
                )
            }
            DestructiveItem::NarrowDecimal { column, from, to } => {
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
            DestructiveItem::DropKey { column, to_table } => {
                tf(error::DESTRUCTIVE_DROP_KEY, &[table, column, to_table])
            }
            DestructiveItem::AddCascadeKey { column, to_table } => tf(
                error::DESTRUCTIVE_ADD_CASCADE_KEY,
                &[table, column, to_table],
            ),
        };
        f.write_str(&line)
    }
}

/// Everything destructive in a set of changes: the tables dropped first,
/// then, case by case, the dropped columns, the type changes, the columns
/// made required, the narrowed lengths and decimals, the dropped keys and
/// the cascade keys added to an existing table. Empty when the changes are
/// safe to apply without `--force`.
pub fn destructive(all_changes: &[Changes]) -> Vec<Destructive> {
    let mut all = table(all_changes);
    all.extend(column(all_changes));
    all.extend(column_type(all_changes));
    all.extend(column_required(all_changes));
    all.extend(column_length(all_changes));
    all.extend(column_decimal(all_changes));
    all.extend(key(all_changes));
    all.extend(cascade_key(all_changes));
    all
}

/// A destructive element of the table `change` is about.
pub(crate) fn found(change: &Changes, item: DestructiveItem) -> Destructive {
    Destructive {
        table: change.table_name.clone(),
        item,
    }
}

/// [`destructive`] as the lines shown to the developer.
pub fn collect_destructive_messages(all_changes: &[Changes]) -> Vec<String> {
    destructive(all_changes)
        .iter()
        .map(Destructive::to_string)
        .collect()
}

/// One line per table about to be dropped, by its name alone.
pub fn dropped_table_messages(tables: &[String]) -> Vec<String> {
    tables
        .iter()
        .map(|table| {
            Destructive {
                table: table.clone(),
                item: DestructiveItem::DropTable,
            }
            .to_string()
        })
        .collect()
}
