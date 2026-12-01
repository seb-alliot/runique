//! `migration status`: only the launch of the migration crate is written.
use crate::{master::FromMaster, migration::utils::launch_crate};
use anyhow::Result;

/// `migration status`: lists the migrations and whether each is applied.
pub(crate) async fn status(from_master: FromMaster) -> Result<()> {
    launch_crate(
        from_master.connection,
        &from_master.paths.migrations,
        &["status"],
    )
    .await
}
