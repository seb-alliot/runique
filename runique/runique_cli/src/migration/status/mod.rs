//! `migration status`: a run cut short is taken back, then the migration
//! crate is launched; the display from the shared reading is not written.
use anyhow::Result;

use crate::{
    master::FromMaster,
    migration::utils::{launch_crate, recover::repair_interrupted_crate},
};

/// `migration status`: lists the migrations and whether each is applied.
pub(crate) async fn status(from_master: FromMaster) -> Result<()> {
    repair_interrupted_crate(&from_master.paths)?;
    launch_crate(
        from_master.connection,
        &from_master.paths.migrations,
        &["status"],
        &[],
    )
    .await
}
