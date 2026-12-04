//! `migration down`: rolls back the last applied migrations. Only the
//! receipt from the master, the recovery of a cut run and the launch of the
//! crate are written.
mod apply;
mod collect_data;
mod treat;
mod validate;

use anyhow::Result;

use crate::master::FromMaster;

/// `migration down`: rolls back the last `count` applied migrations.
pub(crate) async fn down(from_master: FromMaster, count: u32) -> Result<()> {
    let (connection, paths) = collect_data::from_master(from_master);
    collect_data::recover(&paths)?;
    treat::database(connection, &paths.migrations, count).await
}
