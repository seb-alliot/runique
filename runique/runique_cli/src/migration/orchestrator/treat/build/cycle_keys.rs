use crate::migration::types::ParsedFk;

/// Foreign keys of an FK cycle between new tables: Postgres and MySQL refuse
/// a key to a table that doesn't exist yet, so these are left out of their
/// table's CREATE and added once the target exists. SQLite only checks keys
/// when rows are written, so there they stay inline — it can't add one later.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CycleKeys {
    /// This table's keys to tables created after it.
    pub forward: Vec<ParsedFk>,
    /// Keys of tables created before this one that point to it: (their table, key).
    pub closing: Vec<(String, ParsedFk)>,
}
