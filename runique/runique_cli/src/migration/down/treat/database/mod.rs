use anyhow::Result;

use crate::{master::Connection, migration::utils::launch_crate};

/// `migration down` 2.4: launches the migration crate with `down` over the
/// last `count` applied migrations.
pub(in crate::migration::down) async fn database(
    connection: Connection,
    migrations_path: &str,
    count: u32,
) -> Result<()> {
    launch_crate(
        connection,
        migrations_path,
        &["down", "-n", &count.to_string()],
    )
    .await
}
