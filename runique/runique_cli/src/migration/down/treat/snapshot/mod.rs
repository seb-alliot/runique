use anyhow::Result;

use crate::migration::{
    builder_rollback::snapshots::Snapshots,
    down::collect_data::{LeftInFiles, TakenBack},
};

/// The snapshots of the project, and what they become.
pub(in crate::migration::down) struct RolledBack {
    pub(in crate::migration::down) before: Snapshots,
    pub(in crate::migration::down) after: Snapshots,
}

/// `migration down` 2.5: takes the migrations `taken`, the most recent first,
/// out of the snapshots, in memory.
pub(in crate::migration::down) fn snapshot(
    migrations_path: &str,
    taken: Vec<TakenBack>,
) -> Result<RolledBack> {
    let before = Snapshots::read(migrations_path)?;
    let mut after = before.clone();
    for migration in taken {
        match migration.left {
            LeftInFiles::WrittenByHand | LeftInFiles::ItsFileOnly => {}
            LeftInFiles::Snapshots { changes, extended } => {
                after.roll_back(changes, extended.as_deref());
            }
        }
    }
    Ok(RolledBack { before, after })
}
