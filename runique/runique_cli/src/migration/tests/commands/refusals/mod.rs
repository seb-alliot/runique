//! What `makemigrations` refuses, and why: every refusal is checked by the
//! key of the message it ends with, never by `is_err()` alone, and a refusal
//! leaves the project as it was. The messages the command only prints
//! (`println!`, `eprintln!`) can't be read from a test: they are checked by
//! what they report, in the files written or not.
mod destructive_changes;
mod duplicate_table_names;
mod long_names;
mod refusal_messages;
mod refused_project;
mod removed_enum_value;
mod unreadable_entities;
mod unreadable_snapshots;
