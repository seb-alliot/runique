//! Master 4.1: the connection to the project's database.
use crate::master::{Connection, Project, validate::ValidateFeatures};
use anyhow::Result;
use runique_dsl::ast::PkType;
use runique_i18n::tf;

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
            anyhow::anyhow!(tf(
                runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE,
                &[e]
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
