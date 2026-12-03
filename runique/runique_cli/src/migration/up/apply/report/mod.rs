//! `migration up` 4.4: what the run came to, handed to the master, which
//! shows it.

/// What a `migration up` came to.
#[derive(Debug)]
pub(crate) struct ApplyReport {
    /// The migrations given the end of their application, in the order of
    /// `lib.rs`.
    pub(crate) finished: Vec<String>,
    /// How many snapshots of a former format were written again.
    pub(crate) upgraded: usize,
    /// When the migration crate failed: the migrations the database applied
    /// in this run before the error, which the next `up` finishes, and the
    /// error. Under PostgreSQL and SQLite the transaction takes everything
    /// back: none is applied.
    pub(crate) failure: Option<(Vec<String>, anyhow::Error)>,
}

/// The migrations of `after` that were not in `before`: the ones this run
/// applied, among those the database applied whose files are not finished.
pub(crate) fn applied_during(before: &[String], after: Vec<String>) -> Vec<String> {
    after
        .into_iter()
        .filter(|module| !before.contains(module))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // One the database had applied before the run, its files left to finish,
    // is not of this run.
    #[test]
    fn only_what_this_run_applied_is_told() {
        let before = ["m1".to_string()];
        let after = ["m1", "m2", "m3"].map(String::from).to_vec();
        assert_eq!(applied_during(&before, after), ["m2", "m3"]);
        assert!(applied_during(&before, vec!["m1".to_string()]).is_empty());
        assert!(applied_during(&[], Vec::new()).is_empty());
    }
}
