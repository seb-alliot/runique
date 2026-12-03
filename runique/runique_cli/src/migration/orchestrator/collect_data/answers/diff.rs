use crate::migration::builder_data::{
    create::CreateAnswer, delete::DeleteAnswer, rename::RenameAnswer, update::UpdateAnswer,
};

/// The answers of the data builder: what each variant found, placed and
/// checked.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub create: CreateAnswer,
    pub rename: RenameAnswer,
    pub update: UpdateAnswer,
    pub delete: DeleteAnswer,
}

impl Diff {
    /// True when no variant found anything: there is nothing to migrate.
    pub fn is_empty(&self) -> bool {
        self.create.0.is_empty()
            && self.rename.0.is_empty()
            && self.update.0.is_empty()
            && self.delete.0.is_empty()
    }

    /// True when a variant found something in the table `table`: a column,
    /// a key or an index. The table itself, created, renamed or dropped, is
    /// not looked at.
    pub(crate) fn touches(&self, table: &str) -> bool {
        self.rename
            .columns()
            .iter()
            .any(|found| found.table == table)
            || self.rename.keys().iter().any(|found| found.table == table)
            || self
                .rename
                .indexes()
                .iter()
                .any(|found| found.table == table)
            || self
                .create
                .columns()
                .iter()
                .any(|found| found.table == table)
            || self.create.keys().iter().any(|found| found.table == table)
            || self
                .create
                .indexes()
                .iter()
                .any(|found| found.table == table)
            || self
                .update
                .columns()
                .iter()
                .any(|found| found.table == table)
            || self
                .update
                .enum_columns()
                .iter()
                .any(|found| found.table == table)
            || self
                .delete
                .columns()
                .iter()
                .any(|found| found.table == table)
            || self.delete.keys().iter().any(|found| found.table == table)
            || self
                .delete
                .indexes()
                .iter()
                .any(|found| found.table == table)
    }
}
