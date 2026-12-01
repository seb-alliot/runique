use crate::db::DatabaseConfig;

/// What a command knows of the project before it connects.
pub(crate) struct Project {
    /// The database `.env` names, by the app's own rule.
    pub(crate) config: DatabaseConfig,
}
