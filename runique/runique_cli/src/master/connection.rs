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

impl Connection {
    /// The address alone, for the migration crate, which opens its own
    /// connection: the master's ends here.
    pub(crate) fn into_url(self) -> String {
        self.url
    }
}
