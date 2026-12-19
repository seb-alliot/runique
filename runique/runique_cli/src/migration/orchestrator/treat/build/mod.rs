use super::*;

mod alter;
mod builder;
mod content;
mod create_bodies;
mod cycle_keys;
mod enum_file;
mod generate_alter_file;
mod generate_create_file;
mod generate_create_file_in_cycle;
mod generate_drop_file;
mod generate_enum_alter_file;
mod generate_enum_create_file;
mod generate_enum_drop_file;
mod generate_enum_rename_file;
pub(crate) mod instruction;
mod mark_waiting;
mod migration_file;
mod seaorm_alter_file_path;
mod seaorm_alter_module_name;
mod seaorm_create_file_path;
mod seaorm_create_module_name;
mod seaorm_drop_file_path;
mod seaorm_drop_module_name;
mod seaorm_enum_alter_module_name;
mod seaorm_enum_create_module_name;
mod seaorm_enum_drop_module_name;
mod seaorm_enum_extend_module_name;
mod seaorm_enum_rename_module_name;
mod seaorm_extend_file_path;
mod seaorm_extend_module_name;
mod seaorm_rename_module_name;
mod wrap_in_file;
mod written;

use alter::{alter_plan, body_has_code};
use builder::BuilderPlan;
use create_bodies::create_bodies;
pub use cycle_keys::CycleKeys;
pub use generate_alter_file::generate_alter_file;
pub use generate_create_file::generate_create_file;
pub use generate_create_file_in_cycle::generate_create_file_in_cycle;
pub use generate_drop_file::generate_drop_file;
pub use generate_enum_alter_file::generate_enum_alter_file;
pub use generate_enum_create_file::generate_enum_create_file;
pub use generate_enum_drop_file::generate_enum_drop_file;
pub use generate_enum_rename_file::generate_enum_rename_file;
use instruction::File;
use mark_waiting::mark_waiting;
pub(crate) use migration_file::migration_file;
use wrap_in_file::wrap_in_file;
pub(in crate::migration::orchestrator) use written::written;

/// The files of a run, built: the plan they were built from, the files
/// themselves, in the order of the plan, and what becomes of the migrations
/// never applied.
pub(crate) struct Migration {
    pub(crate) plan: ExecutionPlan,
    pub(crate) files: Plan,
    pub(crate) waiting: Waiting,
}

impl ExecutionPlan {
    /// Has each file of the plan written from what it changes, in the
    /// order of the plan. Nothing is written yet.
    pub(in crate::migration::orchestrator) fn build(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
    ) -> Migration {
        let files = written(
            &self.files,
            orchestrator.migrations_path(),
            orchestrator.enum_storage(),
        );
        Migration {
            plan: self,
            files,
            waiting: Waiting::None,
        }
    }
}

pub use seaorm_alter_file_path::seaorm_alter_file_path;
pub use seaorm_alter_module_name::seaorm_alter_module_name;
pub use seaorm_create_file_path::seaorm_create_file_path;
pub use seaorm_create_module_name::seaorm_create_module_name;
pub use seaorm_drop_file_path::seaorm_drop_file_path;
pub use seaorm_drop_module_name::seaorm_drop_module_name;
pub use seaorm_enum_alter_module_name::seaorm_enum_alter_module_name;
pub use seaorm_enum_create_module_name::seaorm_enum_create_module_name;
pub use seaorm_enum_drop_module_name::seaorm_enum_drop_module_name;
pub use seaorm_enum_extend_module_name::seaorm_enum_extend_module_name;
pub use seaorm_enum_rename_module_name::seaorm_enum_rename_module_name;
pub use seaorm_extend_file_path::seaorm_extend_file_path;
pub use seaorm_extend_module_name::seaorm_extend_module_name;
pub use seaorm_rename_module_name::seaorm_rename_module_name;
