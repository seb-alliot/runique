//! Migration / makemigrations CLI tracing.
use super::channels::channels;

channels! {
    /// Migration / makemigrations tracing.
    MigrationTracing {
        /// Plan phase: diff computed, statements generated.
        plan: Useful,
        /// Apply phase: statements executed, snapshot committed.
        apply: Useful,
        /// Rollback phase: atomic revert on failure.
        rollback: Useful,
    }
}
