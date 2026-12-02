use crate::migration::builder_data::{
    create::CreateAnswer, delete::DeleteAnswer, rename::RenameAnswer, update::UpdateAnswer,
};

/// The answers of the data builder: what each variant found, placed and
/// checked.
#[derive(Default)]
pub(crate) struct Diff {
    pub(crate) create: CreateAnswer,
    pub(crate) rename: RenameAnswer,
    pub(crate) update: UpdateAnswer,
    pub(crate) delete: DeleteAnswer,
}

impl Diff {
    /// True when no variant found anything: there is nothing to migrate.
    pub(crate) fn is_empty(&self) -> bool {
        self.create.0.is_empty()
            && self.rename.0.is_empty()
            && self.update.0.is_empty()
            && self.delete.0.is_empty()
    }
}
