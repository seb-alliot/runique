//! The migration engine of the `runique` command. The master
//! (`crate::master`) receives the command, reads the project and hands it
//! over; what the commands do is here, each part in its folder:
//!
//! - `orchestrator`: `makemigrations`, step by step;
//! - `builder_data`: the data builder, which reads the models and the
//!   snapshots and says what there is to act on;
//! - `data`: each type a migration acts on, by action;
//! - `up`, `down`: the commands `migration up` and `migration down`, each
//!   with its steps;
//! - `status`: the command `migration status`;
//! - `utils`: what several of them call: the two branches of a migration
//!   and the destructive elements (`treat`), the status of the migrations,
//!   the recovery of a cut run, the batch of files, the launch of the
//!   migration crate;
//! - `runtime`: what the generated migrations call when they run.
//!
//! The schema of a model, which an application runs with, is
//! `runique::schema`.

pub(crate) mod builder_data;
pub(crate) mod data;
pub(crate) mod down;
pub(crate) mod orchestrator;
pub mod runtime;
pub(crate) mod status;
pub mod types;
pub(crate) mod up;
pub mod utils;

#[cfg(test)]
mod tests;

// Re-exports
pub use builder_data::diff::*;
pub use builder_data::read::started_from;
pub use builder_data::read::{
    check_parallel,
    collect_data::{
        models::*,
        snapshots::{
            enum_snapshot_dir, enum_snapshot_file_path, extend_snapshot_dir,
            extend_snapshot_file_path, parse_create_file, read_enum_snapshots, snapshot_dir,
            snapshot_file_path,
        },
    },
    treat::*,
};
pub use builder_data::{
    create::{Create, CreateAnswer, CreateChecked, CreateFound, CreatePlaced},
    delete::{Delete, DeleteAnswer, DeleteChecked, DeleteFound, DeletePlaced},
    rename::{Rename, RenameAnswer, RenameChecked, RenameFound, RenamePlaced},
    update::{Update, UpdateAnswer, UpdateChecked, UpdateFound, UpdatePlaced},
};
pub use data::Order;
pub use data::{column::col_type_method, table::rename::RENAMED_TABLE};
pub use data::{
    column::{
        create::CreateColumn, delete::DeleteColumn, rename::RenameColumn, update::UpdateColumn,
    },
    enum_column::update::UpdateEnumColumn,
    enum_type::{create::CreateEnumType, delete::DeleteEnumType, rename::RenameEnumType},
    enum_value::{create::CreateEnumValue, delete::DeleteEnumValue, rename::RenameEnumValue},
    index::{create::CreateIndex, delete::DeleteIndex, rename::RenameIndex},
    key::{create::CreateKey, delete::DeleteKey, rename::RenameKey},
    table::{create::CreateTable, delete::DeleteTable, rename::RenameTable},
};
pub use data::{
    key::{create::place::cycle_keys, rename::place::resolve_renamed_keys},
    primary_key::find as primary_key_change,
};
pub use orchestrator::{
    CycleKeys, generate_alter_file, generate_create_file, generate_create_file_in_cycle,
    generate_drop_file, generate_enum_alter_file, generate_enum_create_file,
    generate_enum_rename_file,
};
pub use orchestrator::{
    drop_order,
    lib_file::{ensure_admin_migration_positioned, update_migration_lib},
    topological_sort_changes,
};
pub use orchestrator::{
    seaorm_alter_file_path, seaorm_alter_module_name, seaorm_create_file_path,
    seaorm_create_module_name, seaorm_drop_file_path, seaorm_drop_module_name,
    seaorm_enum_alter_module_name, seaorm_enum_create_module_name, seaorm_enum_file_path,
    seaorm_enum_rename_module_name, seaorm_extend_file_path, seaorm_extend_module_name,
};
pub use sea_query::ForeignKeyAction;
pub use types::*;
pub use up::apply::{
    dropped_table, enum_target, migration_target,
    prepare::{SNAPSHOT_LENGTHS_MARKER, generate_enum_snapshot_file, generate_snapshot_file},
    renamed_table, scan_entities, without_marker,
};
pub(crate) use utils::lib_file::initial_lib;
pub use utils::lib_file::lib_path;
pub use utils::markers::{FROM_MIGRATION, WAIT_MIGRATION};
pub use utils::migration_status::collect_data::applied::read as applied_migrations;
pub use utils::migration_status::collect_data::has_marker;
pub(crate) use utils::migration_status::collect_data::lib_modules;
pub use utils::module_target::{ModuleTarget, module_target};
pub use utils::treat::destructive::treat::*;
