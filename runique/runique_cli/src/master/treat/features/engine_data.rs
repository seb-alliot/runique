use crate::{
    db::DatabaseEngine, master::collect_data::MigrationCrate, utils::migration_crate::Engine,
};

/// What the master knows of the engines of the project, which the
/// validation compares (3.1, 3.2, 3.3).
pub(in crate::master) struct EngineData {
    /// The engine of `.env`.
    pub(in crate::master) env: DatabaseEngine,
    /// The engines the app compiles `runique` with.
    pub(in crate::master) app: Vec<String>,
    /// The migration crate, the features of one out of the workspace kept
    /// to its engines; `None` for a command that doesn't work on the
    /// migrations.
    pub(in crate::master) migration: Option<MigrationCrate>,
}

impl EngineData {
    /// From the engine of `.env`, the features of `runique` in the app and
    /// the migration crate as the master read them.
    pub(in crate::master) fn of(
        env: DatabaseEngine,
        features: &[String],
        migration: Option<MigrationCrate>,
    ) -> Self {
        Self {
            env,
            app: Engine::engines_of(features),
            migration: migration.map(|read| match read {
                MigrationCrate::Alone(Ok(features)) => {
                    MigrationCrate::Alone(Ok(Engine::engines_of(&features)))
                }
                other => other,
            }),
        }
    }
}
