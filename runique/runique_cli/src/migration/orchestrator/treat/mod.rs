//! Orchestrator 2: the changes put in order, then the files built.
use super::*;

mod build;
mod sort;

pub(crate) use build::Migration;
pub use build::{
    CycleKeys, generate_alter_file, generate_create_file, generate_create_file_in_cycle,
    generate_drop_file, generate_enum_alter_file, generate_enum_create_file,
    generate_enum_rename_file,
};
#[cfg(test)]
pub(in crate::migration::orchestrator) use build::{
    build_drop_plan, build_extend_plan, build_main_plan,
};
pub(crate) use build::{instruction, migration_file};
pub use build::{
    seaorm_alter_file_path, seaorm_alter_module_name, seaorm_create_file_path,
    seaorm_create_module_name, seaorm_drop_file_path, seaorm_drop_module_name,
    seaorm_enum_alter_module_name, seaorm_enum_create_module_name, seaorm_enum_file_path,
    seaorm_enum_rename_module_name, seaorm_extend_file_path, seaorm_extend_module_name,
};
pub use sort::drop_order;
pub(crate) use sort::{Followed, RunFile, Sequenced, SortOrder, module_of};
pub(in crate::migration::orchestrator) use sort::{Stage, Stages};
#[cfg(test)]
pub(crate) use sort::{creation_order, from_point, run_files, run_order};
