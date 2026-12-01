//! Master 4.2: one value, `FromMaster`, handed to the command.
mod hand_over;

use super::ApplyConnection;
use crate::{
    master::{Connection, Project},
    migration::EnumStorage,
};
use runique_dsl::ast::PkType;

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
}

impl ApplyConnection {
    /// Puts what the master read and opened beside what the command line
    /// asked for.
    pub(in crate::master) fn transmit(self, command: Command, paths: Paths) -> Transmit {
        Transmit {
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
