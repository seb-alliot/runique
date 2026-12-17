use runique_i18n::{keys::cli::migrate::error, tf};
use sea_orm::DbErr;

use super::definition::NotReplaced;

/// The table or the column to change isn't there.
pub(super) fn missing(table: &str, column: &str) -> DbErr {
    DbErr::Custom(tf(error::REBUILD_COLUMN_MISSING, &[table, column]))
}

/// `what` can't be carried over to the new table, or not safely.
pub(super) fn not_carried(table: &str, what: &str) -> DbErr {
    DbErr::Custom(tf(error::REBUILD_NOT_CARRIED, &[table, what]))
}

/// Dropping the table would delete rows of the tables that point at it.
pub(super) fn keys_enforced(table: &str) -> DbErr {
    DbErr::Custom(tf(error::REBUILD_KEYS_ENFORCED, &[table]))
}

/// A value of `column` is no uuid, and the column becomes one.
pub(super) fn not_uuid(table: &str, column: &str) -> DbErr {
    DbErr::Custom(tf(error::REBUILD_NOT_UUID, &[table, column]))
}

pub(super) fn not_replaced(table: &str, why: NotReplaced) -> DbErr {
    match why {
        NotReplaced::Missing(column) => missing(table, &column),
        NotReplaced::WouldLose(column) => not_carried(table, &column),
    }
}
