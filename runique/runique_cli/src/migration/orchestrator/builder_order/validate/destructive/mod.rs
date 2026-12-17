//! BuilderOrder 3, the question: the destructive elements, table by table, in the
//! order the files of the tables run.
use super::*;
use crate::migration::{
    data::column::create::one_value,
    utils::treat::destructive::{
        treat::follows_pause,
        validate::{Answer, Ask, Console, check_destructive, enum_value_without_change},
    },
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
    /// follows, without a question. The value given to a required column is
    /// recorded on it, and the plan is worked out again with it. With
    /// `force`, nothing is asked. Without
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
            let answer = ask(table.as_str(), items.as_slice());
            if let Some(values) = values_given(&items, &answer) {
                self.fill(&table, &values)?;
                continue;
            }
            self.set_aside(&table)?;
            self.refused.push(table);
            while let Some((table, on)) = follows_pause(
                &self.plan.state.paused[set_aside_before..],
                &self.plan.state,
                &self.plan.diff.create,
                &self.plan.diff.delete,
                &self.plan.diff.rename,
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
        self.work_out_again(state)
    }

    /// Records the value the rows of `table` take in each column of `values`
    /// and works the plan out again with them.
    fn fill(&mut self, table: &str, values: &[(String, String)]) -> Result<()> {
        if values.is_empty() {
            return Ok(());
        }
        let mut state = self.plan.state.clone();
        for (column, value) in values {
            state.fill(table, column, value);
        }
        self.work_out_again(state)
    }

    fn work_out_again(&mut self, state: ReadState) -> Result<()> {
        let diff = answers_of(&state, KeySupport::InPlace)?;
        self.plan = self.plan.again(diff, state);
        Ok(())
    }
}

/// The value of each required column of `items`, as the migration writes
/// it; `None` when the table is to be set aside: refused, or a column left
/// without a value it takes.
fn values_given(items: &[DestructiveItem], answer: &Answer) -> Option<Vec<(String, String)>> {
    let Answer::LetThrough(typed) = answer else {
        return None;
    };
    items
        .iter()
        .filter_map(|item| match item {
            DestructiveItem::AddRequired { column, .. } => Some(column),
            _ => None,
        })
        .map(|column| {
            let (_, value) = typed.iter().find(|(name, _)| *name == column.name)?;
            Some((column.name.clone(), one_value(column, value)?))
        })
        .collect()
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

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;
    use crate::migration::types::{ColumnType, ParsedColumn, ParsedFk, ParsedSchema};

    fn table(name: &str, columns: &[&str], keys_to: &[&str]) -> ParsedSchema {
        ParsedSchema {
            table_name: name.to_string(),
            primary_key: Some(ParsedColumn {
                name: "id".into(),
                col_type: ColumnType::Integer,
                ..ParsedColumn::default()
            }),
            columns: columns
                .iter()
                .map(|column| ParsedColumn {
                    name: (*column).to_string(),
                    col_type: ColumnType::String,
                    max_length: Some(50),
                    ..ParsedColumn::default()
                })
                .collect(),
            foreign_keys: keys_to
                .iter()
                .map(|to| ParsedFk {
                    from_column: format!("{to}_id"),
                    to_table: (*to).to_string(),
                    to_column: "id".into(),
                    on_delete: crate::migration::FkAction::NoAction,
                    on_update: crate::migration::FkAction::NoAction,
                })
                .collect(),
            indexes: Vec::new(),
        }
    }

    /// `users` loses a column, `menus` loses its key to `categories`: two
    /// tables with something to ask about, the second one with a change of
    /// key that SQLite refuses. The plan is the one the answers of an engine
    /// that changes keys in place give.
    fn plan() -> TreatOrder {
        let state = ReadState {
            models: vec![
                table("users", &["username"], &[]),
                table("menus", &["categories_id"], &[]),
                table("categories", &[], &[]),
            ],
            snapshots: vec![
                table("users", &["username", "email"], &[]),
                table("menus", &["categories_id"], &["categories"]),
                table("categories", &[], &[]),
            ],
            ..ReadState::default()
        };
        let diff = answers_of(&state, KeySupport::InPlace).unwrap();
        assert_eq!(diff.destructive.len(), 2, "{:?}", diff.destructive);
        TreatOrder::of(diff, state, Vec::new(), Utc::now())
    }

    fn letting_through(tables: &'static [&'static str]) -> Console {
        Console::Ask(Box::new(move |table: &str, _: &[DestructiveItem]| {
            tables.contains(&table).into()
        }))
    }

    // A table refused is set aside, and what stays is answered again with the
    // engine's own refusals: the key `menus` drops is refused under SQLite.
    #[test]
    fn what_stays_is_answered_again_with_the_refusals_of_the_engine() {
        let error = match SortDestructive::of(
            plan(),
            false,
            &letting_through(&["menus"]),
            KeySupport::Refused,
        ) {
            Err(error) => error,
            Ok(_) => panic!("the key change of `menus` is refused under SQLite"),
        };
        assert!(
            error.chain().any(|cause| {
                cause
                    .downcast_ref::<crate::utils::Refusal>()
                    .is_some_and(|refusal| {
                        refusal.key
                            == runique_i18n::keys::cli::makemigrations::error::SQLITE_KEY_CHANGE
                    })
            }),
            "{error:#}"
        );
    }

    // Nothing refused, nothing set aside: the answers are not asked again,
    // and the plan stays what it was handed.
    #[test]
    fn nothing_is_answered_again_when_no_table_is_refused() {
        let sorted = SortDestructive::of(
            plan(),
            false,
            &letting_through(&["menus", "users"]),
            KeySupport::Refused,
        )
        .unwrap_or_else(|error| panic!("{error:#}"));

        assert!(sorted.refused.is_empty());
        assert!(sorted.followed.is_empty());
        assert_eq!(sorted.plan.diff.destructive.len(), 2);
    }

    // Each question carries the elements of its own table, in the order the
    // files run: `menus` before `users`.
    #[test]
    fn each_question_lists_the_elements_of_its_table_only() {
        use std::sync::{Arc, Mutex};

        let asked = Arc::new(Mutex::new(Vec::<(String, Vec<DestructiveItem>)>::new()));
        let seen = Arc::clone(&asked);
        let console = Console::Ask(Box::new(move |table: &str, items: &[DestructiveItem]| {
            seen.lock()
                .unwrap()
                .push((table.to_string(), items.to_vec()));
            true.into()
        }));

        SortDestructive::of(plan(), false, &console, KeySupport::InPlace)
            .unwrap_or_else(|error| panic!("{error:#}"));

        let asked = asked.lock().unwrap();
        assert_eq!(
            *asked,
            [
                (
                    "menus".to_string(),
                    vec![DestructiveItem::DropKey {
                        table: "menus".into(),
                        column: "categories_id".into(),
                        to_table: "categories".into(),
                    }]
                ),
                (
                    "users".to_string(),
                    vec![DestructiveItem::DropColumn {
                        table: "users".into(),
                        column: "email".into(),
                    }]
                ),
            ]
        );
    }
}
