//! `migration down`, step by step.
use anyhow::Result;

use super::{DownReport, apply, collect_data, treat, validate};
use crate::{master::FromMaster, migration::utils::treat::destructive::validate::Console};

/// `migration down`: rolls back the last `count` migrations of `lib.rs`, then
/// takes them out of the files of the project. What the rows need in a
/// column made required again, or on a value that leaves its enum, is asked
/// before the database is touched; `console` says whether someone can
/// answer. A crate that fails is no error here: the report carries it, with
/// what was rolled back before it, and the master shows both.
pub(crate) async fn down(
    from_master: FromMaster,
    count: u32,
    console: &Console,
) -> Result<DownReport> {
    let (primary_key, connection, paths) = collect_data::from_master(from_master);
    collect_data::recover(&paths)?;
    let status = collect_data::status(&connection, &paths.migrations, count).await?;
    let taken = runique_dsl::with_project_pk(primary_key, || {
        collect_data::taken_back(&paths.migrations, &status.to_undo)
    })?;
    let undone = collect_data::undone(&paths.migrations, status.applied_files())?;
    let to_fill = collect_data::rows_to_fill(&connection.db, &undone).await?;
    validate::one_value_fits(&undone, &to_fill)?;

    let ask: Option<&treat::AskValue> = match console {
        Console::None => None,
        Console::Ask(_) => Some(&treat::ask_in_terminal),
    };
    let answers = treat::answers(&connection.db, &undone, &to_fill, ask).await?;
    let given = validate::all_given(&undone, answers)?;

    let url = connection.url.clone();
    let ran = treat::database(connection, &paths.migrations, status.applied(), &given).await;
    let rolled_back = validate::rolled_back(&url, &paths.migrations, taken).await;
    let Err(error) = ran else {
        return apply::apply(primary_key, &paths, rolled_back?);
    };
    // What the database rolled back before the error leaves the files too.
    // What can't be read or written then is told with the error.
    match rolled_back.and_then(|taken| apply::apply(primary_key, &paths, taken)) {
        Ok(report) => Ok(DownReport {
            failure: Some(error),
            ..report
        }),
        Err(files) => Err(error.context(format!("{files:#}"))),
    }
}
