//! Master 4.2: one value, `FromMaster`, handed to the command.
mod crate_dir;
mod hand_over;

pub(crate) use crate_dir::crate_dir;
use runique_dsl::ast::PkType;

use super::ApplyConnection;
use crate::{
    create_superuser::Prompter,
    db::DatabaseConfig,
    master::Connection,
    migration::{EnumStorage, utils::treat::destructive::validate::Console},
    utils::Locked,
};

/// What a command knows of the project before it connects.
pub(crate) struct Project {
    /// The database `.env` names, by the app's own rule.
    pub(crate) config: DatabaseConfig,
}

/// What the command line asked for, each with the parameters of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// `makemigrations`; `force` lets the destructive changes through.
    MakeMigrations { force: bool },
    /// `migration up`.
    Up,
    /// `migration down`, over the last `count` applied migrations.
    Down { count: u32 },
    /// `migration status`.
    Status,
    /// `create-superuser`: the wizard, on the project's database.
    CreateSuperuser,
}

impl Command {
    /// The lock the command takes for its whole run. `create-superuser`
    /// takes its own only once its questions are answered (`wizard`): the
    /// answers take long, and nothing changes the tables meanwhile.
    pub(crate) fn locked(self) -> Option<Locked> {
        match self {
            Self::MakeMigrations { .. } => Some(Locked::MakeMigrations),
            Self::Up => Some(Locked::Up),
            Self::Down { .. } => Some(Locked::Down),
            Self::Status => Some(Locked::Status),
            Self::CreateSuperuser => None,
        }
    }
}

/// The two folders of the project a command works in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    /// Where the models are.
    pub entities: String,
    /// The `src` of the migration crate.
    pub migrations: String,
}

impl Paths {
    /// Where the models are when the command line doesn't say.
    pub const ENTITIES: &'static str = "src/entities";
    /// The `src` of the migration crate when the command line doesn't say.
    pub const MIGRATIONS: &'static str = "migration/src";
}

impl Default for Paths {
    /// The folders a command works in when the command line doesn't say.
    fn default() -> Self {
        Self {
            entities: Self::ENTITIES.to_string(),
            migrations: Self::MIGRATIONS.to_string(),
        }
    }
}

/// What the master hands to the command it starts: what it read of the
/// project, the connection it opened, and what the command line asked for.
pub(crate) struct FromMaster {
    pub(crate) project: Project,
    /// The type of `Pk` in the project, by the features of `runique`.
    pub(crate) primary_key: PkType,
    /// How the project's database keeps an enum.
    pub(crate) enum_storage: EnumStorage,
    pub(crate) connection: Connection,
    pub(crate) paths: Paths,
    pub(crate) command: Command,
}

/// What is handed over, ready for the command it names.
pub(in crate::master) struct Transmit {
    from_master: FromMaster,
    /// Who answers the question per table of `makemigrations`.
    console: Console,
    /// Who answers the questions of `create-superuser`.
    prompter: Box<dyn Prompter + Send>,
}

impl ApplyConnection {
    /// Puts what the master read and opened beside what the command line
    /// asked for, and who answers its questions.
    pub(in crate::master) fn transmit(
        self,
        command: Command,
        paths: Paths,
        console: Console,
        prompter: Box<dyn Prompter + Send>,
    ) -> Transmit {
        Transmit {
            console,
            prompter,
            from_master: FromMaster {
                // Decided here, once: the engine of `.env` was checked against
                // the features of the project before the connection.
                enum_storage: EnumStorage::of(&self.project.config.engine),
                project: self.project,
                primary_key: self.primary_key,
                connection: self.connection,
                paths,
                command,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each command takes its own lock, and only `create-superuser` takes
    // none here: it takes its own once its questions are answered.
    #[test]
    fn each_command_takes_its_own_lock() {
        assert_eq!(
            Command::MakeMigrations { force: false }.locked(),
            Some(Locked::MakeMigrations)
        );
        assert_eq!(
            Command::MakeMigrations { force: true }.locked(),
            Some(Locked::MakeMigrations)
        );
        assert_eq!(Command::Up.locked(), Some(Locked::Up));
        assert_eq!(Command::Down { count: 1 }.locked(), Some(Locked::Down));
        assert_eq!(Command::Status.locked(), Some(Locked::Status));
        assert_eq!(Command::CreateSuperuser.locked(), None);
    }
}
