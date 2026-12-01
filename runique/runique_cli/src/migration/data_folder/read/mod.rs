//! The read of the data builder: what the project declares (its models,
//! its `extend!{}` blocks), the status of its migrations and what it has
//! migrated (its snapshots), in four steps. It changes nothing: it says what
//! there is to act on.
mod apply;
mod collect_data;
mod treat;
mod validate;

pub use collect_data::{extend, scan};
pub(crate) use collect_data::{rust_files, snapshot};
pub use treat::{enums, model, seaorm, syn_extract};
pub use validate::{check_parallel, started_from};

use crate::{
    master::{FromMaster, with_project_pk},
    migration::{
        migration_status::MigrationFile,
        types::{ParsedEnum, ParsedSchema},
    },
};
use anyhow::Result;
use collect_data::CollectModels;

/// What was read, in the form every step after the reading works on.
#[derive(Default)]
pub(crate) struct ReadState {
    /// The tables of the managed models.
    pub(crate) models: Vec<ParsedSchema>,
    /// The `extend!{}` blocks, one per framework table.
    pub(crate) extensions: Vec<ParsedSchema>,
    /// The tables of the models declared `managed: false`.
    pub(crate) paused: Vec<String>,
    /// (former table, table), as the models declare them.
    pub(crate) renames: Vec<(String, String)>,
    /// Every migration with its status.
    pub(crate) migrations: Vec<MigrationFile>,
    /// The snapshots of the models' tables.
    pub(crate) snapshots: Vec<ParsedSchema>,
    /// The snapshots of the extended framework tables.
    pub(crate) extension_snapshots: Vec<ParsedSchema>,
    /// The snapshots of the enums.
    pub(crate) enums: Vec<ParsedEnum>,
}

/// Reads the project the master handed over: what it declares, the status
/// of its migrations by its connection, what it has migrated. A model or a
/// snapshot that can't be read, two parallel migrations and a migration the
/// database applied that `lib.rs` doesn't name are refused here, before
/// anything is compared or written.
pub(crate) async fn read(from_master: &FromMaster) -> Result<ReadState> {
    let entities_path = from_master.paths.entities.as_str();
    let migrations_path = from_master.paths.migrations.as_str();
    // `Pk` in a model is the project's primary key type, not this build's.
    let declared = with_project_pk(
        entities_path,
        || Ok(from_master.primary_key),
        || CollectModels::collect(entities_path),
    )?;
    Ok(declared
        .collect_status(&from_master.connection.db, migrations_path)
        .await?
        .collect_snapshots(migrations_path)?
        .treat()
        .validate_unreadable(entities_path)?
        .validate_parallel(migrations_path)?
        .validate_unknown()?
        .apply()
        .state)
}
