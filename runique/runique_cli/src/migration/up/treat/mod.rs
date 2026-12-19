//! `migration up` 2: the migration crate is launched, where the CLI of
//! SeaORM applies. Its two cases are not written yet.
mod compensation;
mod transaction;

use anyhow::Result;

use crate::{master::Connection, migration::utils::launch_crate};

/// Launches the migration crate with `up` and waits for its answer.
pub(super) async fn treat(connection: Connection, migrations_path: &str) -> Result<()> {
    launch_crate(connection, migrations_path, &["up"], &[]).await
}
