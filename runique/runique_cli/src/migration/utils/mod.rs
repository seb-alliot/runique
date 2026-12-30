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
mod couples;
mod cycle_keys;
pub(crate) mod database;
mod direction;
mod enum_name_of;
mod error_file;
pub mod generated_modules;
pub(crate) mod given_values;
mod journal;
mod launch;
pub(crate) mod lib_file;
pub(crate) mod migration_status;
mod read_or_refuse;
pub(crate) mod recover;
mod renames;
pub(crate) mod treat;
mod write_files;

pub use couples::couple::Couple;
pub(crate) use couples::couples_where::couples_where;
pub(crate) use couples::declared::couples;
pub(crate) use couples::into_couples::into_couples;
pub(crate) use couples::not_in::not_in;
pub use couples::of_table::of_table;
pub(crate) use couples::picked::picked;
pub(crate) use couples::placed::placed;
pub(crate) use cycle_keys::cycle_keys;
pub(crate) use database::engine_of_backend::engine_of_backend;
pub(crate) use database::has_rows::has_rows;
pub(crate) use database::max_name_length::MAX_NAME_LENGTH;
pub(crate) use database::refuse_long_names::refuse_long_names;
pub(crate) use direction::Direction;
pub(crate) use enum_name_of::enum_name_of;
pub(crate) use error_file::{
    DOWN, MAKEMIGRATIONS, UP, error_files, errors_dir, previous_files, same_name,
};
pub(crate) use generated_modules::action_and_name::action_and_name;
pub use generated_modules::module_file_path::module_file_path;
pub(crate) use generated_modules::module_name::module_name;
pub(crate) use journal::journal;
pub(crate) use launch::{in_project_language, launch_crate, run_migrator};
pub(crate) use read_or_refuse::read_or_refuse;
pub(crate) use renames::brought_in_line::brought_in_line;
pub(crate) use renames::following_renamed_enums::following_renamed_enums;
pub(crate) use renames::rename_steps::rename_steps;
pub(crate) use renames::rename_value_of::rename_value_of;
pub(crate) use renames::snapshot_of::snapshot_of;
pub(crate) use renames::valid_renames::valid_renames;
pub(crate) use write_files::write_files;
