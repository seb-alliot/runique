use anyhow::Result;

use super::{Command, Transmit};
use crate::{
    master::display::{Display, show_applied, show_rolled_back},
    migration::{down::down, orchestrator::run, status::status, up::up},
};

impl Transmit {
    /// Hands `FromMaster` to the command, with the parameter of its own: to
    /// the orchestrator for `makemigrations`, to `migration up | down |
    /// status` directly, and the database with the type of `Pk` to the
    /// wizard of `create-superuser`. The key of the accounts table follows a
    /// feature of the project (`big-pk`, `pk-uuid`), not one of this build.
    pub(in crate::master) async fn hand_over(self) -> Result<()> {
        let from_master = self.from_master;
        let mut prompter = self.prompter;
        match from_master.command {
            Command::MakeMigrations { force } => {
                let written = run(&from_master, force, &self.console).await?;
                Display::of(written, &from_master.paths.migrations).show();
                Ok(())
            }
            Command::Up => show_applied(up(from_master).await?),
            Command::Down { count } => {
                show_rolled_back(down(from_master, count, &self.console).await?)
            }
            Command::Status => status(from_master).await,
            Command::CreateSuperuser => {
                crate::create_superuser::wizard(
                    &from_master.connection.db,
                    from_master.primary_key,
                    &from_master.paths.migrations,
                    &mut *prompter,
                )
                .await
            }
        }
    }
}
