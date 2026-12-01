/// Start of the line a migration that renames a table carries: the name the
/// table had. `migration up` reads it to take the snapshot of that name away.
pub const RENAMED_TABLE: &str = "// runique: renamed table ";
