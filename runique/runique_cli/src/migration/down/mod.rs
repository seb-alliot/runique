//! `migration down`: rolls back the last migrations of `lib.rs`. Only the
//! receipt from the master, the recovery of a cut run, the status of the
//! migrations to roll back and the launch of the crate are written.
mod apply;
mod collect_data;
mod treat;
mod validate;

use anyhow::Result;

use crate::master::FromMaster;

/// `migration down`: rolls back the last `count` migrations of `lib.rs`.
pub(crate) async fn down(from_master: FromMaster, count: u32) -> Result<()> {
    let (connection, paths) = collect_data::from_master(from_master);
    collect_data::recover(&paths)?;
    let status = collect_data::status(&connection, &paths.migrations, count).await?;
    treat::database(connection, &paths.migrations, status.applied()).await
}
