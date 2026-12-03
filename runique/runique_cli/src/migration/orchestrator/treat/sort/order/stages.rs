use super::*;

/// The migrations of a run as the build makes them, stage by stage. The
/// order they are written in is the one of the list of the run
/// (`run_files`), not the one they are filled in.
#[derive(Default)]
pub(crate) struct Stages {
    pub(in crate::migration::orchestrator) files: BTreeMap<Order, Plan>,
}
