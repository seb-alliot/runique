//! `migration down`: rolls back the last migrations of `lib.rs`. The
//! database is rolled back, with the values its rows need; the snapshots and
//! the files of the migrations are not written yet.
mod apply;
mod collect_data;
mod treat;
mod validate;

use anyhow::Result;

use crate::{master::FromMaster, migration::utils::treat::destructive::validate::Console};

/// `migration down`: rolls back the last `count` migrations of `lib.rs`.
/// What the rows need in a column made required again, or on a value that
/// leaves its enum, is asked before the database is touched; `console` says
/// whether someone can answer.
pub(crate) async fn down(from_master: FromMaster, count: u32, console: &Console) -> Result<()> {
    let (connection, paths) = collect_data::from_master(from_master);
    collect_data::recover(&paths)?;
    let status = collect_data::status(&connection, &paths.migrations, count).await?;
    let undone = collect_data::undone(&paths.migrations, status.applied_files())?;
    let to_fill = collect_data::rows_to_fill(&connection.db, &undone).await?;
    validate::one_value_fits(&undone, &to_fill)?;

    let ask: Option<&treat::AskValue> = match console {
        Console::None => None,
        Console::Ask(_) => Some(&treat::ask_in_terminal),
    };
    let answers = treat::answers(&connection.db, &undone, &to_fill, ask).await?;
    let given = validate::all_given(&undone, answers)?;

    treat::database(connection, &paths.migrations, status.applied(), &given).await
}
