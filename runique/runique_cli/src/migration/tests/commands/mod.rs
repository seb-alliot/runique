//! Written from cargo-mutants survivors (2026-10-08): the private steps of
//! `run`: snapshot upgrades, lib.rs editing, ordering, guards.
use database_first::metadata_with;
use dropped_models::{CATEGORIES, MENUS_ALONE, MENUS_IN_CATEGORY};
use enum_migrations::{BOOKS, migration, migration_names};
use plan_helpers::{schema, temp};
use removed_extend_block::{PROFILE_BIO, TEAM, extended_project};
use renamed_tables::{OWNER, named_index, up_and_down};
use snapshots_read_first::with_snapshots;
use test_engines::{
    TestEngine, block_on, nothing_applied, paths, record_in_database, run_on, run_with, shown_in,
    shown_snapshot, sqlite_url,
};
use waiting_replaced::{POSTS, USERS, USERS_BIO, applied, everything, generated, marked, project};
#[macro_use]
mod test_engines;
mod changed_primary_key;
mod database_first;
mod destructive_questions;
mod dropped_and_returned_enums;
mod dropped_models;
mod enum_migrations;
mod enums_beside_other_changes;
mod extend_enums;
mod folders_named_like_files;
mod foreign_keys;
mod interrupted_run;
mod migration_crate_engine;
mod paused_tables;
mod plan_helpers;
mod removed_enum_values;
mod removed_extend_block;
mod renamed_enums;
mod renamed_tables;
mod rolled_back_files;
mod run_stages;
mod run_steps;
mod shared_enum_names;
mod snapshots_read_first;
mod starting_points;
mod waiting_enum_migrations;
mod waiting_replaced;
mod waiting_tag;
mod written_batch;
pub(crate) use plan_helpers::files_of;

use std::{fs, path::Path};

use sea_orm::ConnectionTrait;

use super::*;
use crate::{
    atomic::tests::TempDir,
    master::{BuilderMaster, Command},
    migration::{
        builder_data::read::collect_data::snapshots::*,
        tests::{compare, deleted_of},
        types::ParsedColumn,
        utils::lib_file::*,
    },
};

mod apply;
mod generation;
mod migrator_record;
mod orchestrator_plan;
mod refusals;
mod run;
