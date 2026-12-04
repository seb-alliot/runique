//! BuilderOrder 3, the question: the destructive elements, table by table, in the
//! order the files of the tables run.
use super::*;
use crate::migration::utils::treat::destructive::{
    treat::follows_pause,
    validate::{Ask, Console, check_destructive, enum_value_without_change},
};

/// A table set aside because its file depends on a table set aside before
/// it (`on`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Followed {
    pub(crate) table: String,
    pub(crate) on: String,
}

/// What the question per table leaves: the plan without the tables set
/// aside, and those tables.
pub(in crate::migration::orchestrator) struct SortDestructive {
    pub(in crate::migration::orchestrator) plan: TreatOrder,
    /// The tables refused by the developer.
    pub(in crate::migration::orchestrator) refused: Vec<String>,
    /// The tables that followed one of them.
    pub(in crate::migration::orchestrator) followed: Vec<Followed>,
}

impl SortDestructive {
    /// Asks about each table that has destructive elements, in the order
    /// their files run in `plan`. A table refused is set aside for the run
    /// (`ReadState::pause`), the data builder answers again without it and
    /// the plan is worked out again; a table whose file depends on it
    /// follows, without a question. With `force`, nothing is asked. Without
    /// a console, the run stops. Then, on the tables that go on, a value
    /// that leaves an enum a column uses without a `changed_from` stops the
    /// run, `force` or not.
    pub(in crate::migration::orchestrator) fn of(
        plan: TreatOrder,
        force: bool,
        console: &Console,
        keys: KeySupport,
    ) -> Result<Self> {
        let mut sorted = Self {
            plan,
            refused: Vec::new(),
            followed: Vec::new(),
        };
        if !force && !sorted.plan.diff.destructive.is_empty() {
            match console {
                Console::None => check_destructive(&in_run_order(&sorted.plan), false)?,
                Console::Ask(ask) => {
                    let set_aside_before = sorted.plan.state.paused.len();
                    sorted.ask_per_table(ask, set_aside_before)?
                }
            }
        }
        // Once every table is set aside, what stays is answered again with
        // the engine's own refusals, and the plan worked out a last time: a
        // key that only changed because the table it points to was set
        // aside left with the table that followed it.
        if !sorted.refused.is_empty() {
            let diff = answers_of(&sorted.plan.state, keys)?;
            let state = sorted.plan.state.clone();
            sorted.plan = sorted.plan.again(diff, state);
        }
        enum_value_without_change(&sorted.plan.state, &sorted.plan.diff.delete)?;
        Ok(sorted)
    }

    /// The question, table by table. `set_aside_before` is the number of
    /// tables the models set aside themselves (`managed: false`): those
    /// after it are set aside by this run. While tables are set aside, the
    /// data builder answers without the engine's refusals of keys
    /// (`KeySupport::InPlace`): they are asked once, on what stays (`of`).
    fn ask_per_table(&mut self, ask: &Ask, set_aside_before: usize) -> Result<()> {
        let mut asked: Vec<String> = Vec::new();
        while let Some(table) = next_table(&self.plan, &asked) {
            asked.push(table.clone());
            let items: Vec<DestructiveItem> = in_run_order(&self.plan)
                .into_iter()
                .filter(|item| item.table() == table)
                .collect();
            if ask(table.as_str(), items.as_slice()) {
                continue;
            }
            self.set_aside(&table)?;
            self.refused.push(table);
            while let Some((table, on)) = follows_pause(
                &self.plan.state.paused[set_aside_before..],
                &self.plan.state,
                &self.plan.diff.create,
                &self.plan.diff.delete,
            ) {
                if self.plan.state.paused.contains(&table) {
                    break;
                }
                self.set_aside(&table)?;
                asked.push(table.clone());
                self.followed.push(Followed { table, on });
            }
        }
        Ok(())
    }

    /// Sets `table` aside for the run, has the data builder answer again
    /// without it and works the plan out again.
    fn set_aside(&mut self, table: &str) -> Result<()> {
        let mut state = self.plan.state.clone();
        state.pause(table);
        let diff = answers_of(&state, KeySupport::InPlace)?;
        self.plan = self.plan.again(diff, state);
        Ok(())
    }
}

/// The destructive elements, by the file of their table in `plan`, then by
/// the place of their action in it.
fn in_run_order(plan: &TreatOrder) -> Vec<DestructiveItem> {
    let tables = plan.run_tables();
    let mut items = plan.diff.destructive.clone();
    items.sort_by_key(|item| {
        let file = tables
            .iter()
            .position(|table| *table == item.table())
            .unwrap_or(tables.len());
        (file, item.order())
    });
    items
}

/// The first table not asked yet that has destructive elements.
fn next_table(plan: &TreatOrder, asked: &[String]) -> Option<String> {
    in_run_order(plan)
        .into_iter()
        .map(|item| item.table().to_string())
        .find(|table| !asked.contains(table))
}
