//! The `makemigrations` command: the master (`crate::master`) checks the project
//! and connects, then hands what it holds (`FromMaster`) to the orchestrator (`orchestrator`), which goes through the steps (`steps`):
//! reads the models and the snapshots, compares them, checks what changed,
//! and writes the migration files in one batch.
use crate::{db::DatabaseEngine, migration::*};
use anyhow::Result;
use chrono::Utc;
use runique_i18n::{t, tf};
use std::fs;

use crate::migration::steps::{
    changes::report::{check_destructive, check_identifier_lengths, warn_unmigrated_type_changes},
    generate::{
        init_migrate,
        plan::{
            Plan, Stage, Stages, build_drop_plan, build_enum_plan, build_extend_plan,
            build_main_plan, commit_plan, replace_waiting,
        },
    },
    parser::files::snapshot::snapshot_upgrades,
};

mod orchestrator;
use crate::{
    master::FromMaster,
    migration::{migration_status::MigrationStatus, recover::repair_interrupted_run_with_entities},
};
use orchestrator::BuilderOrchestrator;

#[cfg(test)]
#[path = "tests/commands.rs"]
mod tests;

/// Entry point of the `makemigrations` command: scans models and `extend!{}`
/// blocks, diffs them against their last snapshot, blocks on destructive
/// changes unless `force` is set, then writes the full migration plan atomically.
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
pub(crate) async fn run(from_master: &FromMaster, force: bool) -> Result<()> {
    let entities = from_master.paths.entities.as_str();
    let migrations = from_master.paths.migrations.as_str();
    // Before `lib.rs` is read: a cut run may have left it half written.
    repair_interrupted_run_with_entities(
        std::path::Path::new(migrations),
        std::path::Path::new(entities),
    )?;
    let orchestrator = BuilderOrchestrator::new(from_master)
        .force(force)
        .read()
        .await?;
    // The `extend!{}` blocks are scanned again by the comparison: `Pk` there
    // is the project's primary key type, not this build's.
    crate::master::with_project_pk(
        entities,
        || Ok(from_master.primary_key),
        || {
            orchestrator
                .compare()?
                .check()?
                .order()?
                .create_files()
                .build()
        },
    )
}
