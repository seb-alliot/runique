use super::*;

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

impl BuilderMaster<'_> {
    /// Starts `command` on the project in `paths`. An engine in `.env` the
    /// project is not compiled for or an unreachable database stops it before
    /// anything is read or written.
    pub(crate) async fn execute(self, command: Command, paths: Paths) -> Result<()> {
        // The three that launch the migration crate: what can't run is
        // refused first, before cargo is asked anything.
        match command {
            Command::Up | Command::Down { .. } | Command::Status => {
                migrate::runnable(&paths.migrations)?;
            }
            Command::MakeMigrations { .. } => {}
        }
        let (project, primary_key) = read_project(self.env, self.cargo)?;
        let enum_storage = EnumStorage::of(&project.config.engine);
        let connection = project.connect().await?;
        let from_master = FromMaster {
            project,
            primary_key,
            enum_storage,
            connection,
            paths,
            command,
        };
        match from_master.command {
            Command::MakeMigrations { force } => run(&from_master, force).await,
            Command::Up => migrate::up(from_master).await,
            Command::Down { count } => migrate::down(from_master, count).await,
            Command::Status => migrate::status(from_master).await,
        }
    }
}
