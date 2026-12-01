use super::BuilderMaster;
use anyhow::Result;

impl BuilderMaster<'_> {
    /// `create-superuser`: reads the project and connects, then hands the
    /// database to the wizard. The key of the accounts table follows a
    /// feature of the project (`big-pk`, `pk-uuid`), not one of this build:
    /// it comes from the same answer of cargo as the engine.
    pub(crate) async fn create_superuser(self) -> Result<()> {
        let connected = self.connected().await?;
        crate::create_superuser::wizard(&connected.connection.db, connected.primary_key).await
    }
}
