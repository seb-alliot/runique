use super::*;

mod commit_plan;
pub(crate) mod lib_file;
mod mark_waiting;
mod replace_waiting;

pub(in crate::migration::orchestrator) use commit_plan::commit_plan;
pub(in crate::migration::orchestrator) use mark_waiting::mark_waiting;
pub(in crate::migration::orchestrator) use replace_waiting::replace_waiting;

impl BuilderOrchestrator<'_> {
    /// The final plan: the files of the run in the order of their stages,
    /// taking the place of the migrations that were waiting, written with
    /// `lib.rs` in one batch. All of it, or the project as it was.
    pub(in crate::migration::orchestrator) fn build(self) -> Result<()> {
        if self.main_changes.is_empty()
            && self.extend_planned.is_empty()
            && self.dropped.is_empty()
            && self.enum_changes.is_empty()
        {
            return self.nothing_to_migrate();
        }
        let mut plan = self.stages.in_order(&self.starting_points);
        // While the plan holds the migrations and nothing else.
        let rewritten = replace_waiting(&mut plan, &self.waiting);
        plan.files.extend(self.upgrades);

        let module_count = plan.lib_modules.len();
        commit_plan(&plan, self.migrations_path)?;

        if rewritten {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::info::FILES_READY,
                    &[module_count]
                )
            );
        } else {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::makemigrations::info::WAITING_UNCHANGED,
                    &[self.waiting.len()]
                )
            );
        }
        println!(
            "{}",
            t(runique_i18n::keys::cli::makemigrations::hint::APPLY)
        );
        warn_unmigrated_type_changes(&self.checked);
        Ok(())
    }
}
