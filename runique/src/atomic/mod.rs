//! Batches of files written all or nothing: the `runique_atomic` crate.
pub use runique_atomic::private_file;
pub(crate) use runique_atomic::{AtomicBuilder, SourceItems, remove};

#[cfg(all(test, feature = "sqlite"))]
pub(crate) mod tests {
    pub(crate) use runique_atomic::test_support::TempDir;
}
