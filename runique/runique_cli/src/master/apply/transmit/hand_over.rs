use super::{Command, Transmit};
use crate::migration::{makemigrations::run, steps::apply::migrate};
use anyhow::Result;

impl Transmit {
    /// Hands `FromMaster` to the command, with the parameter of its own: to
    /// the orchestrator for `makemigrations`, to `migration up | down |
    /// status` directly.
    pub(in crate::master) async fn hand_over(self) -> Result<()> {
        let from_master = self.from_master;
        match from_master.command {
            Command::MakeMigrations { force } => run(&from_master, force).await,
            Command::Up => migrate::up(from_master).await,
            Command::Down { count } => migrate::down(from_master, count).await,
            Command::Status => migrate::status(from_master).await,
        }
    }
}
