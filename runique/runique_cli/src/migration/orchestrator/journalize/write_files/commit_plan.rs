use super::*;

/// For the tests of the batch: the whole plan written as one, declared
/// with its journal (`journal_plan`), then written, all of it, or the
/// project as it was. The run goes through `Journal` and `WriteFiles`.
pub(crate) fn commit_plan(plan: &Plan, migrations_path: &str) -> Result<()> {
    write_files(journal_plan(plan, migrations_path)?)?;
    Ok(())
}
