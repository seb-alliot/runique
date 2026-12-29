//! The migration files, one function per kind.
pub(super) mod alter;
pub(super) mod create_bodies;
pub(super) mod cycle_keys;
pub(super) mod enum_file;
pub(super) mod generate_alter_file;
pub(super) mod generate_create_file;
pub(super) mod generate_create_file_in_cycle;
pub(super) mod generate_drop_file;
pub(super) mod generate_enum_alter_file;
pub(super) mod generate_enum_create_file;
pub(super) mod generate_enum_drop_file;
pub(super) mod generate_enum_rename_file;
pub(super) mod written;
