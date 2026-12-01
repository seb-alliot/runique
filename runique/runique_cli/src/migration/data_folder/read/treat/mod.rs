//! Read 2: what was read, in one form. The `model!{}` DSL and the
//! snapshots are turned into tables, columns, keys, indexes and enums
//! (`model`, `seaorm`, `syn_extract`, `enums`); the models are put together
//! (`models`), and the `extend!{}` blocks of one table become one.
pub mod enums;
pub mod model;
pub mod seaorm;
pub mod syn_extract;

mod merge_extend_schemas;
mod models;

pub use merge_extend_schemas::merge_extend_schemas;
#[cfg(test)]
pub(crate) use models::UnknownTarget;
pub(crate) use models::{ModelChecks, treat_models};

use super::{ReadState, collect_data::CollectSnapshots};

pub(in crate::migration::data_folder::read) struct TreatRead {
    pub(in crate::migration::data_folder::read) state: ReadState,
    /// What the validation looks at in the models.
    pub(in crate::migration::data_folder::read) checks: ModelChecks,
}

impl CollectSnapshots {
    /// Puts what was read together.
    pub(in crate::migration::data_folder::read) fn treat(self) -> TreatRead {
        let treated = treat_models(self.declared.files, &self.declared.extensions);
        TreatRead {
            state: ReadState {
                models: treated.schemas,
                extensions: merge_extend_schemas(self.declared.extensions),
                paused: treated.paused,
                renames: treated.renames,
                migrations: self.migrations,
                snapshots: self.snapshots,
                extension_snapshots: self.extension_snapshots,
                enums: self.enums,
            },
            checks: treated.checks,
        }
    }
}
