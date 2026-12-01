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
use runique_i18n::{t, tf};
use std::{collections::BTreeMap, fs, path::PathBuf};

use crate::migration::up::apply::prepare::snapshot_upgrades;
use crate::{
    master::display::warn_unmigrated_type_changes,
    migration::{
        builder_data::create::validate::name_too_long::check_identifier_lengths,
        utils::treat::destructive::validate::check_destructive,
    },
};
use instruction::Order;

pub(crate) use journalize::lib_file;
#[cfg(test)]
use journalize::replace_waiting;
use journalize::{commit_plan, mark_waiting};
use lib_file::{planned_lib, strip_sea_orm_cli_placeholder_file};
use plan::Plan;
#[cfg(test)]
use treat::Stage;
use treat::Stages;
pub use treat::{
    CycleKeys, generate_alter_file, generate_create_file, generate_create_file_in_cycle,
    generate_drop_file, generate_enum_file,
};
#[cfg(test)]
use treat::{build_drop_plan, build_extend_plan, build_main_plan};
pub use treat::{drop_order, topological_sort_changes};
pub(crate) use treat::{instruction, migration_file};
pub use treat::{
    seaorm_alter_file_path, seaorm_alter_module_name, seaorm_create_file_path,
    seaorm_create_module_name, seaorm_drop_file_path, seaorm_drop_module_name,
    seaorm_enum_alter_module_name, seaorm_enum_create_module_name, seaorm_enum_file_path,
    seaorm_enum_rename_module_name, seaorm_extend_file_path, seaorm_extend_module_name,
};

use crate::{
    atomic::SourceItems,
    master::FromMaster,
    migration::utils::{
        journal, migration_status::MigrationStatus, recover::repair_interrupted_run_with_entities,
        write_files,
    },
    utils::init_migrate,
};

#[cfg(test)]
#[path = "../tests/commands.rs"]
mod tests;

pub(crate) struct BuilderOrchestrator<'a> {
    /// What the master handed over, transmitted as it is to the data builder.
    from_master: &'a FromMaster,
    migrations_path: &'a str,
    engine: DatabaseEngine,
    enum_storage: EnumStorage,
    force: bool,
    /// The migrations a new one can start from: those that are not waiting.
    starting_points: Vec<String>,

    // ── what `read` finds ──
    schemas: Vec<ParsedSchema>,
    paused: Vec<String>,
    /// (former table, table), as the models declare them.
    declared_renames: Vec<(String, String)>,
    extend_blocks: Vec<ParsedSchema>,
    /// The snapshots of the models' tables, then of the extended ones.
    migrated: Vec<ParsedSchema>,
    extended: Vec<ParsedSchema>,
    /// The tables whose snapshot doesn't record column lengths: those of
    /// the models, then the extended ones.
    without_lengths: Vec<String>,
    extended_without_lengths: Vec<String>,
    enum_snapshots: Vec<ParsedEnum>,
    /// The migrations no `migration up` applied yet: module and content.
    waiting: Vec<(String, String)>,

    // ── what `compare` finds ──
    main_changes: Vec<Changes>,
    extend_planned: Vec<(ParsedSchema, Changes)>,
    enum_changes: Vec<EnumChanges>,
    dropped: Vec<ParsedSchema>,
    /// Snapshots written in a former format: they go in the same batch.
    upgrades: Vec<(String, String)>,

    /// Every change of the run as `check` saw it: tables, extensions, drops.
    checked: Vec<Changes>,
    timestamp: String,
    stages: Stages,
}

impl<'a> BuilderOrchestrator<'a> {
    /// On the folders the command line named, for the engine the project's
    /// database runs on.
    fn new(from_master: &'a FromMaster) -> Self {
        Self {
            from_master,
            starting_points: Vec::new(),
            migrations_path: &from_master.paths.migrations,
            engine: from_master.project.config.engine.clone(),
            enum_storage: from_master.enum_storage,
            force: false,
            schemas: Vec::new(),
            paused: Vec::new(),
            declared_renames: Vec::new(),
            extend_blocks: Vec::new(),
            migrated: Vec::new(),
            extended: Vec::new(),
            without_lengths: Vec::new(),
            extended_without_lengths: Vec::new(),
            enum_snapshots: Vec::new(),
            waiting: Vec::new(),
            main_changes: Vec::new(),
            extend_planned: Vec::new(),
            enum_changes: Vec::new(),
            dropped: Vec::new(),
            upgrades: Vec::new(),
            checked: Vec::new(),
            timestamp: String::new(),
            stages: Stages::default(),
        }
    }

    /// Lets the destructive changes through.
    fn force(mut self, force: bool) -> Self {
        self.force = force;
        self
    }
}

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
    orchestrator
        .compare()?
        .check()?
        .order()?
        .create_files()
        .build()
}
