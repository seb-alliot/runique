//! `makemigrations`, step by step.
use anyhow::Result;

use super::WriteFiles;
use crate::{master::FromMaster, migration::utils::treat::destructive::validate::Console};

pub(crate) struct BuilderOrchestrator<'a> {
    /// What the master handed over: every step reads it, and it is
    /// transmitted as it is to the data builder.
    pub(super) from_master: &'a FromMaster,
    /// Lets the destructive changes through.
    pub(super) force: bool,
    /// Who answers the question per table.
    pub(super) console: &'a Console,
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
