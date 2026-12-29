//! Pure pipeline tests for `makemigrations`: no DB, no Docker.
//!
//! These cover the regressions found during the 2026-06-11 session:
//! - literal `[default: X]` values must be parsed and emitted,
//! - `bool` is a v2 type (nullable unless `required`),
//! - a CASCADE FK on a brand-new table is not a destructive change,
//! - the snapshot round-trip is stable (parse → snapshot → reparse → diff empty),
//! - enum value additions are detected.
//!
//! Laid out by what is tested: `parser`, `diff`, `generate`, `changes`, and
//! `pipeline` for what goes through all of them. What several of them share
//! is here.
mod cases;
mod changes;
mod diff;
mod generate;
mod parser;
mod pipeline;
mod pipeline_helpers;

use super::*;
pub(crate) use crate::migration::data::table::sample_table;
use pipeline_helpers::{
    BLOG_SRC, TYPES_MODEL, added_column, added_index, added_key, answered, cascade_fk, col,
    dropped_column, dropped_index, dropped_key, fk, parse_model, person, renamed_column, up_down,
    updated_column,
};
pub(crate) use pipeline_helpers::{
    alter_file, compare, compare_renamed, created_of, deleted_of, destructive_lines, plan_src,
    renamed_of, updated_of, write_manifest,
};
