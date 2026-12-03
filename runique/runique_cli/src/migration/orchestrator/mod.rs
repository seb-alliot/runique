//! The orchestrator of `makemigrations`: the master (`crate::master`) checks
//! the project and connects, then hands what it holds (`FromMaster`) here.
//! Its steps, each in its folder: it takes what the master gave, hands it
//! to the data builder and takes its answer (`collect_data`), puts the
//! changes in order and has the files built (`treat`), checks what changed
//! (`validate`), then writes the migration files in one batch
//! (`journalize`).
mod collect_data;
mod journalize;
mod plan;
mod treat;
mod validate;

use crate::{db::DatabaseEngine, migration::*};
use anyhow::Result;
use chrono::Utc;
#[cfg(test)]
use runique_i18n::{t, tf};
use std::{collections::BTreeMap, fs, path::PathBuf};

use crate::migration::builder_data::read::ReadState;
use crate::migration::utils::treat::destructive::validate::Console;
pub use collect_data::Diff;

use collect_data::{CollectRoute, Transmit, answers_of};
#[cfg(test)]
use journalize::commit_plan;
pub(crate) use journalize::{MigrateResult, WriteFiles};
use plan::Plan;
pub(crate) use treat::Followed;
use treat::Stages;
pub use treat::drop_order;
pub use treat::{
    CycleKeys, generate_alter_file, generate_create_file, generate_create_file_in_cycle,
    generate_drop_file, generate_enum_alter_file, generate_enum_create_file,
    generate_enum_rename_file,
};
use treat::{Migration, RunFile};
#[cfg(test)]
use treat::{SortOrder, Stage};
#[cfg(test)]
use treat::{build_drop_plan, build_extend_plan, build_main_plan};
#[cfg(test)]
pub(crate) use treat::{creation_order, from_point, run_files, run_order};
pub(crate) use treat::{instruction, migration_file};
pub use treat::{
    seaorm_alter_file_path, seaorm_alter_module_name, seaorm_create_file_path,
    seaorm_create_module_name, seaorm_drop_file_path, seaorm_drop_module_name,
    seaorm_enum_alter_module_name, seaorm_enum_create_module_name, seaorm_enum_file_path,
    seaorm_enum_rename_module_name, seaorm_extend_file_path, seaorm_extend_module_name,
};
use validate::Validated;
#[cfg(test)]
use validate::new_key_to_later_table;

use crate::{
    atomic::SourceItems,
    master::FromMaster,
    migration::utils::{journal, recover::repair_interrupted_run_with_entities, write_files},
    utils::init_migrate,
};

#[cfg(test)]
#[path = "../tests/commands.rs"]
mod tests;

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
/// still waiting, instead of piling on them.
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
    let route = transmit.answers()?.route();
    let journal = match route.changed() {
        false => route.nothing_to_migrate(&orchestrator, &transmit)?,
        true => route
            .sort(&orchestrator, &transmit)?
            .build(&orchestrator)
            .validate()?
            .journal(&orchestrator, &transmit)?,
    };
    journal.write()
}
