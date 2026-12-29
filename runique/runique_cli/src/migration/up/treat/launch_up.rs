//! The migration crate launched for `up`.
use anyhow::Result;

use crate::{master::Connection, migration::utils::launch_crate};

/// Launches the migration crate with `up` and waits for its answer.
pub(in crate::migration::up) async fn treat(
    connection: Connection,
    migrations_path: &str,
) -> Result<()> {
    launch_crate(connection, migrations_path, &["up"], &[]).await
}
