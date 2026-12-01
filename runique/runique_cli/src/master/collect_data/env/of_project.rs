use crate::master::BuilderMaster;

impl BuilderMaster<'_> {
    /// The master of the project the command runs in: its `.env` is loaded
    /// into the process first, then read as any environment.
    pub(crate) fn of_project() -> Self {
        dotenvy::dotenv().ok();
        Self::new()
    }
}
