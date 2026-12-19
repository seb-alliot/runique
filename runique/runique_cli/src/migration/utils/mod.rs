//! What several commands call: the two branches of a migration and the
//! destructive elements (`treat`), the status of the migrations, the
//! recovery of a cut run, the batch of files a command writes, the launch
//! of the migration crate, what a migration module is about by its name,
//! the marks a generated migration carries, the `lib.rs` of a new
//! migration crate, what a snapshot holds once the renames of a run are
//! followed, the snapshot of a thing under its name or its former one, and
//! the folder of the errors (`error_file`), and the indexes MySQL asks for
//! (`mysql_indexes`), the renames that
//! hold (`valid_renames`) and the order they can run in (`rename_steps`),
//! whether a table has a row (`has_rows`) and the values typed for
//! `migration down` (`given_values`).
mod action_and_name;
mod brought_in_line;
mod couple;
mod couples_where;
mod cycle_keys;
mod direction;
mod engine_of_backend;
mod enum_name_of;
mod error_file;
mod following_renamed_enums;
pub(crate) mod given_values;
mod has_rows;
mod journal;
mod launch;
pub(crate) mod lib_file;
pub mod markers;
mod max_name_length;
pub(crate) mod migration_status;
mod module_file_path;
mod module_name;
pub mod module_target;
pub(crate) mod mysql_indexes;
mod not_in;
mod of_table;
mod picked;
mod placed;
mod read_or_refuse;
pub(crate) mod recover;
mod refuse_long_names;
mod rename_steps;
mod snapshot_of;
pub(crate) mod treat;
mod valid_renames;
mod write_files;

pub(crate) use action_and_name::action_and_name;
pub(crate) use brought_in_line::brought_in_line;
pub use couple::Couple;
pub(crate) use couples_where::couples_where;
pub(crate) use cycle_keys::cycle_keys;
pub(crate) use direction::Direction;
pub(crate) use engine_of_backend::engine_of_backend;
pub(crate) use enum_name_of::enum_name_of;
pub(crate) use error_file::{
    DOWN, MAKEMIGRATIONS, UP, error_files, errors_dir, previous_files, same_name,
};
pub(crate) use following_renamed_enums::following_renamed_enums;
pub(crate) use has_rows::has_rows;
pub(crate) use journal::journal;
pub(crate) use launch::{launch_crate, run_migrator};
pub(crate) use max_name_length::MAX_NAME_LENGTH;
pub use module_file_path::module_file_path;
pub(crate) use module_name::module_name;
pub(crate) use not_in::not_in;
pub use of_table::of_table;
pub(crate) use picked::picked;
pub(crate) use placed::placed;
pub(crate) use read_or_refuse::read_or_refuse;
pub(crate) use refuse_long_names::refuse_long_names;
pub(crate) use rename_steps::rename_steps;
pub(crate) use snapshot_of::snapshot_of;
pub(crate) use valid_renames::valid_renames;
pub(crate) use write_files::write_files;
