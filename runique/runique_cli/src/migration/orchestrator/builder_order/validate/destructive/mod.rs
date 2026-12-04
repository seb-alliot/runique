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

/// What the question per table leaves: the answers without the tables set
/// aside, and the state they were asked on.
pub(in crate::migration::orchestrator) struct SortDestructive {
    pub(in crate::migration::orchestrator) diff: Diff,
    pub(in crate::migration::orchestrator) state: ReadState,
    /// The tables refused by the developer.
    pub(in crate::migration::orchestrator) refused: Vec<String>,
    /// The tables that followed one of them.
    pub(in crate::migration::orchestrator) followed: Vec<Followed>,
}

impl SortDestructive {
    /// Asks about each table that has destructive elements, in the order
    /// their files run. A table refused is set aside for the run
    /// (`ReadState::pause`) and the data builder answers again without it;
    /// a table whose file depends on it follows, without a question. With
    /// `force`, nothing is asked. Without a console, the run stops. Then, on
    /// the tables that go on, a value that leaves an enum a column uses
    /// without a `changed_from` stops the run, `force` or not.
    pub(in crate::migration::orchestrator) fn of(
        diff: Diff,
        state: &ReadState,
        force: bool,
        console: &Console,
        keys: KeySupport,
    ) -> Result<Self> {
        let mut sorted = Self {
            diff,
            state: state.clone(),
            refused: Vec::new(),
            followed: Vec::new(),
        };
        if !force && !sorted.diff.destructive.is_empty() {
            match console {
                Console::None => {
                    check_destructive(&in_run_order(&sorted.state, &sorted.diff), false)?
                }
                Console::Ask(ask) => sorted.ask_per_table(ask, state.paused.len())?,
            }
        }
        // Once every table is set aside, what stays is answered again with
        // the engine's own refusals: a key that only changed because the
        // table it points to was set aside left with the table that
        // followed it.
        if !sorted.refused.is_empty() {
            sorted.diff = answers_of(&sorted.state, keys)?;
        }
        enum_value_without_change(&sorted.state, &sorted.diff.delete)?;
        Ok(sorted)
    }

    /// The question, table by table. `set_aside_before` is the number of
    /// tables the models set aside themselves (`managed: false`): those
    /// after it are set aside by this run. While tables are set aside, the
    /// data builder answers without the engine's refusals of keys
    /// (`KeySupport::InPlace`): they are asked once, on what stays (`of`).
    fn ask_per_table(&mut self, ask: &Ask, set_aside_before: usize) -> Result<()> {
        let mut asked: Vec<String> = Vec::new();
        while let Some(table) = next_table(&self.state, &self.diff, &asked) {
            asked.push(table.clone());
            let items: Vec<DestructiveItem> = in_run_order(&self.state, &self.diff)
                .into_iter()
                .filter(|item| item.table() == table)
                .collect();
            if ask(table.as_str(), items.as_slice()) {
                continue;
            }
            self.state.pause(&table);
            self.refused.push(table);
            self.diff = answers_of(&self.state, KeySupport::InPlace)?;
            while let Some((table, on)) = follows_pause(
                &self.state.paused[set_aside_before..],
                &self.state,
                &self.diff.create,
                &self.diff.delete,
            ) {
                if self.state.paused.contains(&table) {
                    break;
                }
                self.state.pause(&table);
                asked.push(table.clone());
                self.followed.push(Followed { table, on });
                self.diff = answers_of(&self.state, KeySupport::InPlace)?;
            }
        }
        Ok(())
    }
}

/// The tables in the order their files run.
fn run_tables(state: &ReadState, diff: &Diff) -> Vec<String> {
    let order = SortOrder::of(state, diff);
    order
        .renamed
        .iter()
        .map(|renamed| renamed.to.clone())
        .chain(order.created.iter().map(|c| c.table.table_name.clone()))
        .chain(order.existing)
        .chain(order.extended)
        .chain(order.dropped.iter().map(|d| d.table.table_name.clone()))
        .collect()
}

/// The destructive elements, by the file of their table, then by the place
/// of their action in it.
fn in_run_order(state: &ReadState, diff: &Diff) -> Vec<DestructiveItem> {
    let tables = run_tables(state, diff);
    let mut items = diff.destructive.clone();
    items.sort_by_key(|item| {
        let file = tables
            .iter()
            .position(|table| table == item.table())
            .unwrap_or(tables.len());
        (file, item.order())
    });
    items
}

/// The first table not asked yet that has destructive elements.
fn next_table(state: &ReadState, diff: &Diff, asked: &[String]) -> Option<String> {
    in_run_order(state, diff)
        .into_iter()
        .map(|item| item.table().to_string())
        .find(|table| !asked.contains(table))
}
