use super::Connection;

impl Connection {
    /// The address alone, for the migration crate, which opens its own
    /// connection: the master's ends here.
    pub(crate) fn into_url(self) -> String {
        self.url
    }
}
