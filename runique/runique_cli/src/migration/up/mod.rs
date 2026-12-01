//! `migration up`: applies the migrations still waiting, then finishes
//! them.
pub(crate) mod apply;
mod collect_data;
mod treat;
mod validate;

use crate::master::FromMaster;
use anyhow::Result;

/// `migration up`: applies every pending migration, then records what was
/// applied (see [`apply::record_applied`]).
pub(crate) async fn up(from_master: FromMaster) -> Result<()> {
    let (primary_key, connection, paths) = collect_data::from_master(from_master);
    collect_data::recover(&paths)?;
    treat::treat(connection, &paths.migrations).await?;
    apply::apply(primary_key, &paths)
}
