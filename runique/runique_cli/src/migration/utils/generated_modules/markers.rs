/// First line of generated migration that no `migration up` applied yet.
pub const WAIT_MIGRATION: &str = "// runique: waiting migrate up";

/// Start of the line a generated migration carries under its tag: the
/// migration it starts from for its table, or `none` for the first one. Two
/// migrations of a table starting from the same one were written in parallel.
pub const FROM_MIGRATION: &str = "// runique: from ";
