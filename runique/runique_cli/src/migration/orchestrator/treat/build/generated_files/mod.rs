//! The migration files, one function per kind.
//!
//! An enum is one object, whatever the number of columns that use it: what
//! creates it, renames it, drops it or changes its values has files of its
//! own, never the files of the tables. They hold the same calls on every
//! engine: kept as text in the column, an enum has no type to create, and
//! the call does nothing there.
pub(super) mod alter;
pub(super) mod create_bodies;
pub(super) mod cycle_keys;
pub(super) mod generate_alter_file;
pub(super) mod generate_create_file;
pub(super) mod generate_create_file_in_cycle;
pub(super) mod generate_drop_file;
pub(super) mod generate_enum_alter_file;
pub(super) mod generate_enum_create_file;
pub(super) mod generate_enum_drop_file;
pub(super) mod generate_enum_rename_file;
pub(super) mod written;
