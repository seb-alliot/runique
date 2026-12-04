//! `migration up`: applies the migrations still waiting, then finishes
//! the ones the database applied.
pub(crate) mod apply;
mod collect_data;
mod treat;
mod validate;

use anyhow::Result;
pub(crate) use apply::report::ApplyReport;
use apply::report::applied_during;

use crate::master::FromMaster;

/// `migration up`: applies every pending migration, then gives each
/// migration the database applied the end of its application (see
/// [`apply::record_applied`]). The status is read twice: before the
/// database is touched, then once it took the run, which says the
/// migrations whose files are to be finished. A crate that fails is no
/// error here: the report carries it, with what the database applied before
/// it, and the master shows both.
pub(crate) async fn up(from_master: FromMaster) -> Result<ApplyReport> {
    let (primary_key, connection, paths) = collect_data::from_master(from_master);
    collect_data::recover(&paths)?;
    let before = collect_data::status(&connection, &paths.migrations).await?;
    let url = connection.url.clone();
    if let Err(error) = treat::treat(connection, &paths.migrations).await {
        // Read back for the report only: what can't be read leaves it empty,
        // and the error of the crate is the one told.
        let applied = validate::validate(&url, &paths.migrations)
            .await
            .map(|after| applied_during(&before.not_finished(), after.to_finish))
            .unwrap_or_default();
        return Ok(ApplyReport {
            finished: Vec::new(),
            upgraded: 0,
            failure: Some((applied, error)),
        });
    }
    let validated = validate::validate(&url, &paths.migrations).await?;
    let recorded = apply::apply(primary_key, &paths, &validated.to_finish)?;
    Ok(ApplyReport {
        finished: recorded.finished,
        upgraded: recorded.upgraded,
        failure: None,
    })
}
