//! Master 1.1: the keys of `.env`, loaded into the process, then read.
mod configuration;
mod of_project;

use anyhow::Result;
use configuration::configuration;

use crate::{
    db::DatabaseConfig,
    master::{BuilderMaster, Cargo},
};

/// The database the keys of `.env` name. Cargo is not asked yet: what asks
/// it goes on to the next step.
pub(in crate::master) struct CollectEnv<'a> {
    pub(in crate::master) config: DatabaseConfig,
    pub(in crate::master) cargo: Cargo<'a>,
}

impl<'a> BuilderMaster<'a> {
    /// Reads the keys; an error when what the project sets is not enough.
    pub(in crate::master) fn collect_env(self) -> Result<CollectEnv<'a>> {
        Ok(CollectEnv {
            config: configuration(self.env)?,
            cargo: self.cargo,
        })
    }
}
