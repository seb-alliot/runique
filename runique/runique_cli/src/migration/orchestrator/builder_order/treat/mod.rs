//! BuilderOrder 2: the provisional plan: the changes put in order of
//! priority (the files of the enums before or after the tables, the tables
//! in the order of their keys), then the files of the run, their names and what each
//! starts from.
use chrono::DateTime;

use super::*;

mod from_point;
mod order;

pub(crate) use from_point::{RunFile, from_point};
#[cfg(test)]
pub(in crate::migration::orchestrator) use order::Stage;
pub use order::drop_order;
use order::timestamp;
pub(crate) use order::{FileChanges, SortOrder, run_files};
#[cfg(test)]
pub(crate) use order::{creation_order, run_order};

/// The plan of the answers, before or after the developer is asked: what
/// it is worked out from and the files of the run in the order they are
/// written.
pub(in crate::migration::orchestrator) struct TreatOrder {
    pub(in crate::migration::orchestrator) diff: Diff,
    pub(in crate::migration::orchestrator) state: ReadState,
    pub(in crate::migration::orchestrator) storage: EnumStorage,
    pub(in crate::migration::orchestrator) starting_points: Vec<String>,
    pub(in crate::migration::orchestrator) now: DateTime<Utc>,
    pub(in crate::migration::orchestrator) files: Vec<RunFile>,
}

impl TreatOrder {
    /// Works the plan out on `diff`, answered on `state`: the order of the
    /// tables, the files of the run named with the first second from `now` that no migration of
    /// `starting_points` carries, and the migration each file starts from.
    pub(in crate::migration::orchestrator) fn of(
        diff: Diff,
        state: ReadState,
        storage: EnumStorage,
        starting_points: Vec<String>,
        now: DateTime<Utc>,
    ) -> Self {
        let order = SortOrder::of(&state, &diff);
        let stamp = timestamp(now, &starting_points);
        let files = from_point(run_files(&stamp, &diff, &order, storage), &starting_points);
        Self {
            diff,
            state,
            storage,
            starting_points,
            now,
            files,
        }
    }

    /// The plan worked out again on answers given again (`diff`), on the
    /// state they were given on: what a question changed.
    pub(in crate::migration::orchestrator) fn again(&self, diff: Diff, state: ReadState) -> Self {
        Self::of(
            diff,
            state,
            self.storage,
            self.starting_points.clone(),
            self.now,
        )
    }

    /// The tables of the plan in the order their files run.
    pub(in crate::migration::orchestrator) fn run_tables(&self) -> Vec<&str> {
        self.files
            .iter()
            .filter_map(|file| file.changes.table())
            .collect()
    }
}

impl CollectOrder {
    /// Works out the provisional plan, before the developer is asked
    /// anything.
    pub(in crate::migration::orchestrator) fn treat(self) -> TreatOrder {
        TreatOrder::of(
            self.diff,
            self.state,
            self.storage,
            self.starting_points,
            self.now,
        )
    }
}
