//! The builder of a migration: one method per case, an action then its
//! object, as in `instruction`. Called in any order, each case is put where
//! it runs, and `down` is `up` read backwards.
//!
//! ```rust,ignore
//! BuilderPlan::plan(storage)
//!     .rename_column("books", "genre", "style")
//!     .delete_column("books", &former)   // put last, whatever the order of the calls
//!     .create_enum_value("genre", "Essai")
//!     .build()
//! ```
//!
//! A migration planned for the way a database keeps its enums holds what
//! there is to run on it and nothing else (`Instruction::runs_on`).
mod builder_plan;
mod create_column;
mod create_cycle_keys;
mod create_enum_type;
mod create_enum_value;
mod create_extension;
mod create_index;
mod create_key;
mod create_table;
mod delete_column;
mod delete_cycle_keys;
mod delete_enum_type;
mod delete_enum_value;
mod delete_index;
mod delete_key;
mod delete_table;
mod modify_column;
mod modify_enum_column;
mod rename_column;
mod rename_enum_type;
mod rename_enum_value;
mod rename_index;
mod rename_key;
mod rename_table;

use super::instruction::{Create, Delete, File, Instruction, Modify, Rename};
use crate::migration::{
    data::{
        enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
        enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
        table::rename::RenameTable,
    },
    types::{EnumPlace, ParsedColumn, ParsedFk, ParsedIndex, ParsedSchema},
};
pub(in crate::migration::orchestrator::treat::build) use builder_plan::BuilderPlan;
