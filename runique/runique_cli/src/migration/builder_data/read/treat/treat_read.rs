//! What was read, put together.
use super::{
    super::{ReadState, collect_data::CollectSnapshots},
    ModelChecks, adopt_extension_lengths,
    column_lengths::without_lengths::without_lengths,
    merge_extend_schemas, treat_models,
};

pub(in crate::migration::builder_data::read) struct TreatRead {
    pub(in crate::migration::builder_data::read) state: ReadState,
    /// What the validation looks at in the models.
    pub(in crate::migration::builder_data::read) checks: ModelChecks,
    /// Why what could not be read wasn't, for the validation to refuse.
    pub(in crate::migration::builder_data::read) unreadable: Vec<anyhow::Error>,
}

impl CollectSnapshots {
    /// Puts what was read together.
    pub(in crate::migration::builder_data::read) fn treat(self) -> TreatRead {
        let treated = treat_models(
            self.declared.files,
            &self.declared.extensions,
            &self.declared.folder,
        );
        let extensions = merge_extend_schemas(self.declared.extensions);
        let snapshots_without_lengths = without_lengths(&self.snapshots);
        let extension_snapshots = adopt_extension_lengths(self.extension_snapshots, &extensions);
        TreatRead {
            state: ReadState {
                models: treated.schemas,
                extensions,
                paused: treated.paused,
                renames: treated.renames,
                migrations: self.migrations,
                tables_to_come: self.tables_to_come,
                migrations_folder: self.folder,
                entities_folder: self.declared.folder,
                snapshots: self.snapshots.into_iter().map(|read| read.schema).collect(),
                snapshots_without_lengths,
                extension_snapshots,
                enums: self.enums,
            },
            checks: treated.checks,
            unreadable: self.unreadable,
        }
    }
}
