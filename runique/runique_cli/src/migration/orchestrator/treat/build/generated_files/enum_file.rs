//! The migration file of an enum: what creates it, what renames it, or what
//! changes its values. An enum is one object, whatever the number of columns
//! that use it, and its changes are written once, never in the files of the
//! tables: `generate_enum_create_file`, `generate_enum_rename_file`,
//! `generate_enum_alter_file`.
//!
//! The file is written for the database of the project, which the command
//! is connected to: it holds the instructions there is something to run for
//! by the way that database keeps an enum, and nothing else
//! (`Instruction::runs_on`). Kept as a type of its own, an enum is created
//! and given values; kept as text in the column, only a renamed value has
//! rows to write.

/// What the file holds when its engine has nothing to run for the enum.
pub(in crate::migration::orchestrator::treat::build) fn nothing_to_run(name: &str) -> String {
    format!(
        "        // Nothing to run on this engine for the enum {:?}:\n        // applied, this migration records it.\n\n",
        name.trim_matches('"')
    )
}
