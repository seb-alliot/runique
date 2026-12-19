use anyhow::Result;

use crate::{
    master::Connection,
    migration::utils::{given_values::GivenValue, launch_crate},
};

/// `migration down` 2.4: launches the migration crate with `down` over the
/// last `applied` migrations the database holds; none, and the crate is not
/// launched. `given` are the values they ask for.
pub(in crate::migration::down) async fn database(
    connection: Connection,
    migrations_path: &str,
    applied: u32,
    given: &[GivenValue],
) -> Result<()> {
    if applied == 0 {
        return Ok(());
    }
    launch_crate(
        connection,
        migrations_path,
        &["down", "-n", &applied.to_string()],
        given,
    )
    .await
}
