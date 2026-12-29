//! `AdminView`: which generated page a declared route replaces.

/// Whether a declarative admin route replaces a generated view or stands alone.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum AdminView {
    Detail,
    /// A standalone page inside the admin boundary, not an override.
    Standalone,
}
