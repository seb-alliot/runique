use anyhow::Result;

use super::launch;
use crate::{master::Connection, migration::utils::given_values::GivenValue};

/// Launches the project's migration crate with `args`. Only the address goes
/// on: the crate opens its own connection, the master's is closed first.
/// `given` are the values its migrations ask for.
pub(crate) async fn launch_crate(
    connection: Connection,
    migrations_path: &str,
    args: &[&str],
    given: &[GivenValue],
) -> Result<()> {
    let url = connection.into_url();
    launch(migrations_path, args, &url, given).await
}
