use super::*;

impl BuilderOrchestrator<'_> {
    /// Reads what the project declares (models, `extend!{}` blocks) and what
    /// it has migrated (snapshots of tables, of extensions, of enums), then
    /// the migrations still waiting. A migration the database applied that
    /// `lib.rs` does not name is refused first, before anything is read or
    /// written; parallel runs are refused here too, before anything is
    /// compared.
    pub(in crate::migration::makemigrations) fn read(mut self) -> Result<Self> {
        let mut unknown: Vec<&str> = Vec::new();
        let mut waiting: Vec<String> = Vec::new();
        for file in &self.migrations {
            match file.status {
                MigrationStatus::Unknown => unknown.push(&file.name),
                MigrationStatus::NeverApplied | MigrationStatus::NotFinished => {
                    waiting.push(file.name.clone());
                }
                MigrationStatus::NotAppliedHere | MigrationStatus::Finished => {
                    self.starting_points.push(file.name.clone());
                }
            }
        }
        if !unknown.is_empty() {
            anyhow::bail!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
                    &[unknown.join("\n  ")]
                )
            );
        }

        let ScannedEntities {
            schemas,
            paused,
            renames,
        } = scan_models(self.entities_path)?;
        if !paused.is_empty() {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::info::PAUSED_TABLES,
                    &[paused.join(", ")]
                )
            );
        }
        self.schemas = schemas;
        self.paused = paused;
        self.declared_renames = renames;

        init_migrate::ensure(self.migrations_path, self.engine.clone().into())?;

        self.migrated = snapshot::read_all(self.migrations_path)?;
        check_parallel(self.migrations_path)?;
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

        self.extended = snapshot::read_extend(self.migrations_path)?;
        self.enum_snapshots = read_enum_snapshots(self.migrations_path)?;
        self.extend_blocks = merge_extend_schemas(scan_extend_blocks(self.entities_path)?);
        Ok(self)
    }
}
