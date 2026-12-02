//! Batches of files written all or nothing: the `runique_atomic` crate.
#[cfg(test)]
pub(crate) use runique_atomic::interrupted;
pub(crate) use runique_atomic::{AtomicBuilder, SourceItems, recover_from, recover_from_both};

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) use runique_atomic::support::{TempDir, cut_journal};
}
