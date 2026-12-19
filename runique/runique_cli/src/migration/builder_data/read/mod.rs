//! The read of the data builder: what the project declares (its models,
//! its `extend!{}` blocks), the status of its migrations and what it has
//! migrated (its snapshots), in four steps. It changes nothing: it says what
//! there is to act on.
pub(crate) mod apply;
pub(crate) mod collect_data;
pub(crate) mod treat;
pub mod validate;

use anyhow::Result;
use collect_data::{CollectModels, EntitiesFolder, MigrationsFolder};
use treat::NameChange;
pub use validate::{check_parallel, started_from};

use crate::{
    master::FromMaster,
    migration::{
        types::{ParsedEnum, ParsedSchema},
        utils::migration_status::MigrationFile,
    },
};

/// What was read, in the form every step after the reading works on.
#[derive(Clone, Default)]
pub(crate) struct ReadState {
    /// The tables of the managed models.
    pub(crate) models: Vec<ParsedSchema>,
    /// The `extend!{}` blocks, one per framework table.
    pub(crate) extensions: Vec<ParsedSchema>,
    /// The tables of the models declared `managed: false`.
    pub(crate) paused: Vec<String>,
    /// The table renames the models declare.
    pub(crate) renames: Vec<NameChange>,
    /// Every migration with its status.
    pub(crate) migrations: Vec<MigrationFile>,
    /// The extended framework tables this database doesn't have yet: created
    /// by the next `migration up`, they have no rows.
    pub(crate) tables_to_come: Vec<String>,
    /// The folder of the migrations as the batch of the run finds it.
    pub(crate) migrations_folder: MigrationsFolder,
    /// The entities folder as the batch of the run finds it: its `mod.rs`
    /// and its files.
    pub(crate) entities_folder: EntitiesFolder,
    /// The snapshots of the models' tables, as they are read.
    pub(crate) snapshots: Vec<ParsedSchema>,
    /// Those of them written before column lengths were recorded, by table.
    pub(crate) snapshots_without_lengths: Vec<String>,
    /// The snapshots of the extended framework tables, ready to be compared:
    /// one that doesn't record lengths took those of its block.
    pub(crate) extension_snapshots: Vec<ParsedSchema>,
    /// The snapshots of the enums.
    pub(crate) enums: Vec<ParsedEnum>,
}

/// Reads the project the master handed over: what it declares, the status
/// of its migrations by its connection, what it has migrated. A model or a
/// snapshot that can't be read, two parallel migrations, a migration the
/// database applied that `lib.rs` doesn't name and a migration not applied on
/// this database or not finished are refused here, before anything is compared or
/// written. The reading itself refuses nothing: it
/// notes what it can't read, and the validation refuses it once everything
/// is read.
pub(crate) async fn read(from_master: &FromMaster) -> Result<ReadState> {
    let entities_path = from_master.paths.entities.as_str();
    let migrations_path = from_master.paths.migrations.as_str();
    // `Pk` in a model is the project's primary key type, not this build's.
    let declared = runique_dsl::with_project_pk(from_master.primary_key, || {
        CollectModels::collect(entities_path)
    });
    Ok(declared
        .collect_status(&from_master.connection.db, migrations_path)
        .await?
        .collect_state(migrations_path)
        .collect_snapshots(migrations_path)
        .treat()
        .validate_unreadable(entities_path)?
        .validate_parallel(migrations_path)?
        .validate_unknown()?
        .validate_waiting()?
        .apply()
        .state)
}
