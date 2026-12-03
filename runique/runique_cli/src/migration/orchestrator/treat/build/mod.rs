use super::*;

mod alter;
mod build_drop_plan;
mod build_enum_plan;
mod build_extend_plan;
mod build_main_plan;
mod builder;
mod create_bodies;
mod cycle_keys;
mod enum_file;
mod enum_types;
mod files_of;
mod generate_alter_file;
mod generate_create_file;
mod generate_create_file_in_cycle;
mod generate_drop_file;
mod generate_enum_alter_file;
mod generate_enum_create_file;
mod generate_enum_rename_file;
pub(crate) mod instruction;
mod migration_file;
mod seaorm_alter_file_path;
mod seaorm_alter_module_name;
mod seaorm_create_file_path;
mod seaorm_create_module_name;
mod seaorm_drop_file_path;
mod seaorm_drop_module_name;
mod seaorm_enum_alter_module_name;
mod seaorm_enum_create_module_name;
mod seaorm_enum_file_path;
mod seaorm_enum_rename_module_name;
mod seaorm_extend_file_path;
mod seaorm_extend_module_name;
mod timestamp;
mod wrap_in_file;

use crate::migration::data::key::key_changes_guard;
use alter::{alter_plan, body_has_code};
use builder::BuilderPlan;
use create_bodies::create_bodies;
pub use cycle_keys::CycleKeys;
use enum_types::enum_types;
pub use generate_alter_file::generate_alter_file;
pub use generate_create_file::generate_create_file;
pub use generate_create_file_in_cycle::generate_create_file_in_cycle;
pub use generate_drop_file::generate_drop_file;
pub use generate_enum_alter_file::generate_enum_alter_file;
pub use generate_enum_create_file::generate_enum_create_file;
pub use generate_enum_rename_file::generate_enum_rename_file;
use instruction::File;
pub(crate) use migration_file::migration_file;
use timestamp::timestamp;
use wrap_in_file::wrap_in_file;

pub(in crate::migration::orchestrator) use build_drop_plan::build_drop_plan;
pub(in crate::migration::orchestrator) use build_enum_plan::build_enum_plan;
pub(in crate::migration::orchestrator) use build_extend_plan::build_extend_plan;
pub(in crate::migration::orchestrator) use build_main_plan::build_main_plan;

impl BuilderOrchestrator<'_> {
    /// Has one file created per change, each put in its stage. Nothing is
    /// written yet, and no file knows yet which migration it starts from:
    /// `build` says it, once the stages are in order.
    pub(in crate::migration::orchestrator) fn create_files(mut self) -> Self {
        // What the files of the run are named with: never the second of a
        // migration that was applied, whose file would be written again.
        let timestamp = timestamp(Utc::now(), &self.starting_points);
        let (migrations_path, timestamp, storage) =
            (self.migrations_path, timestamp.as_str(), self.enum_storage);
        let stages = &mut self.stages;
        let (renamed, created, deleted) = (&self.diff.rename, &self.diff.create, &self.diff.delete);

        // An enum that is new, or that takes another name, comes before the
        // tables that use it; one whose values change comes after them, once
        // every place has its new name. One file per enum, in the order the
        // models declare them.
        build_enum_plan(
            stages.files_of(Stage::CreateEnums),
            created.enum_types().into_iter().map(|created| {
                (
                    seaorm_enum_create_module_name(timestamp, &created.name),
                    generate_enum_create_file(&created, storage),
                )
            }),
            migrations_path,
        );
        build_enum_plan(
            stages.files_of(Stage::RenameEnums),
            renamed.enum_types().into_iter().map(|renamed| {
                (
                    seaorm_enum_rename_module_name(timestamp, &renamed.to),
                    generate_enum_rename_file(&renamed, storage),
                )
            }),
            migrations_path,
        );
        build_enum_plan(
            stages.files_of(Stage::EnumValues),
            self.enums_declared.iter().filter_map(|name| {
                let (renamed, created, deleted) = (
                    renamed.enum_values(name),
                    created.enum_values(name),
                    deleted.enum_values(name),
                );
                (!(renamed.is_empty() && created.is_empty() && deleted.is_empty())).then(|| {
                    (
                        seaorm_enum_alter_module_name(timestamp, name),
                        generate_enum_alter_file(name, &renamed, &created, &deleted, storage),
                    )
                })
            }),
            migrations_path,
        );
        let tables = stages.files_of(Stage::Tables);
        build_main_plan(
            tables,
            &self.renamed,
            &self.created,
            &self.existing,
            &self.diff,
            migrations_path,
            timestamp,
        );
        build_extend_plan(
            tables,
            &self.extended,
            &self.diff,
            migrations_path,
            timestamp,
        );
        build_drop_plan(
            stages.files_of(Stage::DropTables),
            &self.dropped,
            &deleted.enum_types(),
            migrations_path,
            timestamp,
        );
        self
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
pub use seaorm_enum_file_path::seaorm_enum_file_path;
pub use seaorm_enum_rename_module_name::seaorm_enum_rename_module_name;
pub use seaorm_extend_file_path::seaorm_extend_file_path;
pub use seaorm_extend_module_name::seaorm_extend_module_name;
