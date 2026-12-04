use anyhow::Result;

use super::launch;
use crate::master::Connection;

/// Launches the project's migration crate with `args`. Only the address goes
/// on: the crate opens its own connection, the master's is closed first.
pub(crate) async fn launch_crate(
    connection: Connection,
    migrations_path: &str,
    args: &[&str],
) -> Result<()> {
    let url = connection.into_url();
    launch(migrations_path, args, &url).await
}
