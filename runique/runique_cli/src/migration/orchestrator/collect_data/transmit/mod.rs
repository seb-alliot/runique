//! Orchestrator 1.3: what the master gave, handed to the data builder.
use super::*;
use crate::migration::builder_data::read::read;

/// What the read handed back.
pub(crate) struct Transmit {
    /// What the step before found: whether a cut run was taken back.
    pub(crate) recover: Recover,
    /// What the project declares, the status of its migrations, what it has
    /// migrated.
    pub(crate) state: ReadState,
}

impl Transmit {
    /// The migrations a new one can start from: every migration of the
    /// project, the read having stopped on one that is not applied and
    /// finished.
    pub(crate) fn starting_points(&self) -> Vec<String> {
        self.state
            .migrations
            .iter()
            .map(|file| file.name.clone())
            .collect()
    }
}

impl Recover {
    /// Hands what the master gave to the data builder and takes its answer
    /// (`builder_data::read`): what the project declares, the status of its
    /// migrations, what it has migrated. What the read refuses stops the
    /// run here, before anything is compared or written. Then the migration
    /// crate is written when the project has none.
    pub(in crate::migration::orchestrator) async fn transmit(
        self,
        orchestrator: &BuilderOrchestrator<'_>,
    ) -> Result<Transmit> {
        let migrations_path = orchestrator.migrations_path();
        let state = read(orchestrator.from_master).await?;
        init_migrate::ensure(migrations_path, orchestrator.engine().into())?;
        fs::create_dir_all(snapshot_dir(migrations_path))?;
        Ok(Transmit {
            recover: self,
            state,
        })
    }
}
