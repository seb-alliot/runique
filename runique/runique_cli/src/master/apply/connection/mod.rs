//! Master 4.1: the connection to the project's database.
mod into_url;

use crate::master::{Project, validate::ValidateFeatures};
use crate::utils::Refusal;
use anyhow::Result;
use runique_dsl::ast::PkType;
use sea_orm::DatabaseConnection;

/// The project's database, as the master connects to it for every command.
pub(crate) struct Connection {
    /// For the commands that work on the database themselves.
    pub(crate) db: DatabaseConnection,
    /// The address that answered, for the migration crate: the URL of
    /// `DATABASE_URL`, or the one of the `DB_*` keys when it didn't. It holds
    /// the password.
    pub(crate) url: String,
}

/// The project, connected to.
pub(in crate::master) struct ApplyConnection {
    pub(in crate::master) project: Project,
    pub(in crate::master) primary_key: PkType,
    pub(in crate::master) connection: Connection,
}

impl ValidateFeatures {
    /// The one entry point to the database, the same for every command: it
    /// connects by what `.env` sets, once the project is read. An unreachable
    /// database stops the command there, before anything is written.
    pub(in crate::master) async fn apply_connection(self) -> Result<ApplyConnection> {
        let (db, answered) = self.project.config.connect_resolved().await.map_err(|e| {
            anyhow::Error::new(Refusal::new(
                runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE,
                [e],
            ))
        })?;
        let url = answered.url.clone();
        Ok(ApplyConnection {
            connection: Connection { db, url },
            project: self.project,
            primary_key: self.primary_key,
        })
    }
}
