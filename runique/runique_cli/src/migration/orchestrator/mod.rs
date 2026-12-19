//! The orchestrator of `makemigrations`: the master (`crate::master`) checks
//! the project and connects, then hands what it holds (`FromMaster`) here.
//! Its steps, each in its folder: it takes what the master gave, hands it
//! to the data builder and takes its answer (`collect_data`), hands the
//! answer to the organizer of the modifications, which returns the
//! execution plan (`builder_order`), has the files built (`treat`), works
//! out the batch on the folder of the migrations as the read found it and
//! refuses a file already there (`validate`), then writes the migration
//! files in one batch (`journalize`).
mod builder_order;
mod collect_data;
mod journalize;
mod plan;
mod treat;
mod validate;

use std::{fs, path::PathBuf};

use anyhow::Result;
pub(crate) use builder_order::Followed;
#[cfg(test)]
use builder_order::SortOrder;
#[cfg(test)]
use builder_order::Stage;
pub use builder_order::drop_order;
use builder_order::{ExecutionPlan, FileChanges, RunFile};
#[cfg(test)]
pub(crate) use builder_order::{creation_order, from_point, run_files, run_order};
use chrono::Utc;
pub use collect_data::Diff;
use collect_data::{CollectRoute, Transmit, answers_of};
#[cfg(test)]
use journalize::commit_plan;
pub(crate) use journalize::{MigrateResult, WriteFiles};
use plan::Plan;
#[cfg(test)]
use runique_i18n::{t, tf};
#[cfg(test)]
use treat::written;
pub use treat::{
    CycleKeys, generate_alter_file, generate_create_file, generate_create_file_in_cycle,
    generate_drop_file, generate_enum_alter_file, generate_enum_create_file,
    generate_enum_drop_file, generate_enum_rename_file, seaorm_alter_file_path,
    seaorm_alter_module_name, seaorm_create_file_path, seaorm_create_module_name,
    seaorm_drop_file_path, seaorm_drop_module_name, seaorm_enum_alter_module_name,
    seaorm_enum_create_module_name, seaorm_enum_drop_module_name, seaorm_enum_extend_module_name,
    seaorm_enum_rename_module_name, seaorm_extend_file_path, seaorm_extend_module_name,
    seaorm_rename_module_name,
};
use treat::{Migration, Waiting};
pub(crate) use treat::{instruction, migration_file};
use validate::Validated;

#[cfg(test)]
use crate::db::DatabaseEngine;
use crate::{
    atomic::SourceItems,
    master::FromMaster,
    migration::{
        builder_data::read::ReadState,
        utils::{
            journal, recover::repair_interrupted_run_with_entities,
            treat::destructive::validate::Console, write_files,
        },
        *,
    },
};

#[cfg(test)]
#[path = "../tests/commands.rs"]
pub(crate) mod tests;

pub(crate) struct BuilderOrchestrator<'a> {
    /// What the master handed over: every step reads it, and it is
    /// transmitted as it is to the data builder.
    from_master: &'a FromMaster,
    /// Lets the destructive changes through.
    force: bool,
    /// Who answers the question per table.
    console: &'a Console,
}

impl<'a> BuilderOrchestrator<'a> {
    /// On what the master handed over, asking `console`.
    fn new(from_master: &'a FromMaster, console: &'a Console) -> Self {
        Self {
            from_master,
            force: false,
            console,
        }
    }

    /// Lets the destructive changes through.
    fn force(mut self, force: bool) -> Self {
        self.force = force;
        self
    }
}

/// Entry point of the `makemigrations` command: scans models and `extend!{}`
/// blocks, diffs them against their last snapshot, asks `console` about the
/// destructive changes table by table unless `force` is set (a table refused
/// is set aside for the run), then writes the full migration plan atomically.
///
/// A snapshot is the state of a table once `migration up` applied it: this
/// command never writes one. Run again before anything was applied, it starts
/// from the same snapshots and its result takes the place of the migrations
/// never applied, instead of piling on them.
///
/// `from_master` holds the project the master read and the database it is
/// connected to. A run the power cut short is taken back first: the steps
/// start from a project that is whole. The read then says what the project
/// declares and what its database applied.
pub(crate) async fn run(
    from_master: &FromMaster,
    force: bool,
    console: &Console,
) -> Result<WriteFiles> {
    let orchestrator = BuilderOrchestrator::new(from_master, console).force(force);
    // Before `lib.rs` is read: a cut run may have left it half written.
    let transmit = orchestrator.recover()?.transmit(&orchestrator).await?;
    let route = transmit.answers(orchestrator.enum_storage())?.route();
    let migration = match route.changed() {
        false => route.nothing_to_migrate(),
        true => route.order(&orchestrator, &transmit)?.build(&orchestrator),
    };
    let (folder, migrations_path, entities) = (
        &transmit.state.migrations_folder,
        orchestrator.migrations_path(),
        &transmit.state.entities_folder,
    );
    migration
        .replace_waiting(&folder.waiting)
        .validate_folder(folder, migrations_path, entities)
        .validate_existing(folder, migrations_path)?
        .journal(&orchestrator, &transmit)?
        .write()
}
