use super::*;

/// What a command knows of the project before it connects.
pub(super) struct Project {
    /// The database `.env` names, by the app's own rule.
    pub(super) config: DatabaseConfig,
    /// The type of `Pk` in the project, by the features of `runique`.
    pub(super) primary_key: PkType,
}

/// Reads the project, and refuses an engine in `.env` that it is not
/// compiled for. Nothing is connected to yet, nothing is written.
///
/// Cargo is asked once: the engine the project is compiled for and the type
/// of `Pk` come from the same features.
pub(super) fn read_project(env: Env<'_>, cargo: Cargo<'_>) -> Result<Project> {
    let config = migrate::configuration(env)?;
    let features = project_pk::features_of(&cargo()?)?;
    project_engine::check(&config.engine, &features)?;
    Ok(Project {
        config,
        primary_key: project_pk::pk_of(&features),
    })
}
