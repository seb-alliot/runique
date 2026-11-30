use super::*;
use sea_orm::DatabaseConnection;

/// The project's database, as the master connects to it for every command.
pub(super) struct Connection {
    /// For the commands that work on the database themselves.
    pub(super) db: DatabaseConnection,
    /// The address that answered, for the migration crate: the URL of
    /// `DATABASE_URL`, or the one of the `DB_*` keys when it didn't. It holds
    /// the password.
    pub(super) url: String,
}

impl Project {
    /// The one entry point to the database, the same for every command: it
    /// connects by what `.env` sets, once the project is read. An unreachable
    /// database stops the command there, before anything is written.
    pub(super) async fn connect(&self) -> Result<Connection> {
        let (db, answered) = self.config.connect_resolved().await.map_err(|e| {
            anyhow::anyhow!(tf(
                runique_i18n::keys::makemigrations::error::DATABASE_UNREACHABLE,
                &[e]
            ))
        })?;
        Ok(Connection {
            db,
            url: answered.url.clone(),
        })
    }
}
