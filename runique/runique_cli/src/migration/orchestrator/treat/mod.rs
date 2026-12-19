//! Orchestrator 2: the files built from the execution plan (`build`), then
//! put in the place of the migrations never applied (`replace_waiting`).
use super::*;

mod build;
mod replace_waiting;

#[cfg(test)]
pub(in crate::migration::orchestrator) use build::written;
pub use build::{
    CycleKeys, generate_alter_file, generate_create_file, generate_create_file_in_cycle,
    generate_drop_file, generate_enum_alter_file, generate_enum_create_file,
    generate_enum_drop_file, generate_enum_rename_file, seaorm_alter_file_path,
    seaorm_alter_module_name, seaorm_create_file_path, seaorm_create_module_name,
    seaorm_drop_file_path, seaorm_drop_module_name, seaorm_enum_alter_module_name,
    seaorm_enum_create_module_name, seaorm_enum_drop_module_name, seaorm_enum_extend_module_name,
    seaorm_enum_rename_module_name, seaorm_extend_file_path, seaorm_extend_module_name,
    seaorm_rename_module_name,
};
pub(crate) use build::{Migration, instruction, migration_file};
pub(crate) use replace_waiting::Waiting;

impl CollectRoute {
    /// The run found no change: no file is built, and the run goes on to
    /// the validation all the same, with an empty plan. Its batch empties
    /// the folder of the errors, drops the `sea-orm-cli migrate init`
    /// placeholder and wires the framework's tables into a `lib.rs` that
    /// lacks them: a project without a model of its own still needs them
    /// (accounts, sessions).
    pub(in crate::migration::orchestrator) fn nothing_to_migrate(self) -> Migration {
        Migration {
            plan: ExecutionPlan::default(),
            files: Plan::default(),
            waiting: Waiting::None,
        }
    }
}
