//! The migration plan: the files of a run, in the order they run, written in
//! one atomic commit. What changed is computed before, in `diff`, and
//! checked in `changes`.
mod build_drop_plan;
mod build_enum_plan;
mod build_extend_plan;
mod build_main_plan;
mod commit_plan;
mod mark_waiting;
mod replace_waiting;
mod stage;
mod stages;
mod starting_points;
mod waiting_migrations;

use crate::{
    atomic::SourceItems,
    db::DatabaseEngine,
    migration::{
        helpers::{journal, write_files},
        steps::generate::lib_file::{lib_modules, planned_lib, strip_sea_orm_cli_placeholder_file},
        *,
    },
};
use anyhow::Result;
use std::{collections::BTreeMap, fs, path::PathBuf};

use mark_waiting::mark_waiting;

pub(crate) use crate::migration::steps::generate::instruction::Order;
pub(crate) use build_drop_plan::build_drop_plan;
pub(crate) use build_enum_plan::build_enum_plan;
pub(crate) use build_extend_plan::build_extend_plan;
pub(crate) use build_main_plan::build_main_plan;
pub(crate) use commit_plan::commit_plan;
pub(crate) use replace_waiting::replace_waiting;
pub(crate) use stage::Stage;
pub(crate) use stages::Stages;
pub(crate) use starting_points::starting_points;
pub(crate) use waiting_migrations::waiting_migrations;

/// A fully-computed migration plan: everything to create/write/register, no side effects.
/// Built before any IO so the destructive guard and a single atomic commit can run on it.
#[derive(Default)]
pub(crate) struct Plan {
    /// (path, content) files to write
    pub(crate) files: Vec<(String, String)>,
    /// migration modules to register in `lib.rs`, in order
    pub(crate) lib_modules: Vec<String>,
    /// waiting migrations this run replaces: their file is removed and their
    /// module taken out of `lib.rs`
    pub(crate) dropped_modules: Vec<String>,
}
