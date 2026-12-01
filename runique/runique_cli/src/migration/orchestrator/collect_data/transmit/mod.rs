use super::*;
use crate::migration::builder_data::read::{ReadState, read};

impl BuilderOrchestrator<'_> {
    /// Hands what the master gave to the data builder and takes its answer
    /// (`builder_data::read`): what the project declares, the status of its
    /// migrations, what it has migrated. What the read refuses
    /// stops the run here, before anything is compared or written. Then the
    /// migration crate is written when the project has none, and the
    /// migrations still waiting are read.
    pub(in crate::migration::orchestrator) async fn read(mut self) -> Result<Self> {
        let ReadState {
            models,
            extensions,
            paused,
            renames,
            migrations,
            snapshots,
            snapshots_without_lengths,
            extension_snapshots,
            extension_snapshots_without_lengths,
            enums,
        } = read(self.from_master).await?;
        if !paused.is_empty() {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::info::PAUSED_TABLES,
                    &[paused.join(", ")]
                )
            );
        }

        let mut waiting: Vec<String> = Vec::new();
        for file in &migrations {
            match file.status {
                MigrationStatus::NeverApplied | MigrationStatus::NotFinished => {
                    waiting.push(file.name.clone());
                }
                MigrationStatus::NotAppliedHere | MigrationStatus::Finished => {
                    self.starting_points.push(file.name.clone());
                }
                // Refused by the read.
                MigrationStatus::Unknown => {}
            }
        }
        self.schemas = models;
        self.paused = paused;
        self.declared_renames = renames;
        self.extend_blocks = extensions;
        self.migrated = snapshots;
        self.without_lengths = snapshots_without_lengths;
        self.extended = extension_snapshots;
        self.extended_without_lengths = extension_snapshots_without_lengths;
        self.enum_snapshots = enums;

        init_migrate::ensure(self.migrations_path, self.engine.clone().into())?;
        // `replace_waiting` compares what a waiting migration holds with the
        // one just computed: its content, read here.
        self.waiting = waiting
            .into_iter()
            .filter_map(|module| {
                let file = format!("{}/{module}.rs", self.migrations_path);
                Some((module, fs::read_to_string(file).ok()?))
            })
            .collect();
        fs::create_dir_all(snapshot_dir(self.migrations_path))?;
        Ok(self)
    }
}
