//! The orchestrator of `makemigrations`: the master (`crate::master`) checks
//! the project and connects, then hands what it holds (`FromMaster`) here.
//! Its steps, each in its folder: it takes what the master gave, hands it
//! to the data builder and takes its answer (`collect_data`), hands the
//! answer to the organizer of the modifications, which returns the
//! execution plan (`builder_order`), has the files built (`treat`), works
//! out the batch on the folder of the migrations as the read found it and
//! refuses a file already there (`validate`), then writes the migration
//! files in one batch (`journalize`).
mod orchestrate_run;
pub(crate) use orchestrate_run::{BuilderOrchestrator, run};

use std::{fs, path::PathBuf};

use anyhow::Result;
use builder_order::{ExecutionPlan, FileChanges, RunFile};
#[cfg(test)]
use builder_order::{SortOrder, Stage};
use chrono::Utc;
use collect_data::{CollectRoute, Transmit, answers_of};
#[cfg(test)]
use journalize::commit_plan;
use plan::Plan;
#[cfg(test)]
use runique_i18n::{t, tf};
#[cfg(test)]
use treat::written;
use treat::{Migration, Waiting};
use validate::Validated;

#[cfg(test)]
use crate::db::DatabaseEngine;
use crate::{
    atomic::SourceItems,
    migration::{
        builder_data::read::ReadState,
        utils::{journal, recover::repair_interrupted_run_with_entities, write_files},
        *,
    },
};

mod builder_order;
mod collect_data;
mod journalize;
mod plan;
mod treat;
mod validate;
pub(crate) use builder_order::Followed;
pub use builder_order::drop_order;
#[cfg(test)]
pub(crate) use builder_order::{creation_order, from_point, run_files, run_order};
pub use collect_data::Diff;
pub(crate) use journalize::{MigrateResult, WriteFiles};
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
pub(crate) use treat::{instruction, migration_file};

#[cfg(test)]
#[path = "../tests/commands/mod.rs"]
pub(crate) mod tests;
