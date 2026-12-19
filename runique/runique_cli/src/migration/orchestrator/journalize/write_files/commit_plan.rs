use super::*;
use crate::migration::{
    builder_data::read::collect_data::{EntitiesFolder, MigrationsFolder},
    utils::read_or_refuse,
};

/// For the tests of the batch: the whole plan written as one, the way a run
/// writes it: the folder of the migrations read (`MigrationsFolder::read`),
/// the batch worked out and checked (`validate_folder`, `validate_existing`),
/// declared with its journal, then written, all of it, or the project as it
/// was. The run goes through `Journal` and `WriteFiles`.
pub(crate) fn commit_plan(plan: &Plan, migrations_path: &str) -> Result<()> {
    let folder = read_or_refuse(|unreadable| MigrationsFolder::read(migrations_path, unreadable))?;
    let migration = Migration {
        plan: ExecutionPlan::default(),
        files: Plan {
            files: plan.files.clone(),
            lib_modules: plan.lib_modules.clone(),
        },
        waiting: Waiting::None,
    };
    let validated = migration
        .validate_folder(&folder, migrations_path, &EntitiesFolder::default())
        .validate_existing(&folder, migrations_path)?;
    write_files(journal(migrations_path, None, validated.files)?)?;
    Ok(())
}
