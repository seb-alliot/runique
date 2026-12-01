use super::*;

impl BuilderMaster<'_> {
    /// `create-superuser`: reads the project and connects, then hands the
    /// database to the wizard. The key of the accounts table follows a
    /// feature of the project (`big-pk`, `pk-uuid`), not one of this build:
    /// it comes from the same answer of cargo as the engine.
    pub(crate) async fn create_superuser(self) -> Result<()> {
        let (project, primary_key) = read_project(self.env, self.cargo)?;
        let db = project.connect().await?.db;
        crate::create_superuser::wizard(&db, primary_key).await
    }
}
