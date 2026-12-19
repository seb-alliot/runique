use crate::migration::{
    builder_data::{
        create::CreateAnswer, delete::DeleteAnswer, rename::RenameAnswer, update::UpdateAnswer,
    },
    utils::{Couple, of_table, treat::destructive::treat::DestructiveItem},
};

/// The answers of the data builder: what each variant found, placed and
/// checked.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub create: CreateAnswer,
    pub rename: RenameAnswer,
    pub update: UpdateAnswer,
    pub delete: DeleteAnswer,

    // ── what the step keeps beside the answers ──
    /// What the run would lose, or may, in the order of the couples: the
    /// sort puts them in the order they run.
    pub destructive: Vec<DestructiveItem>,
    /// The names of the enums, in the order the models declare them: the
    /// order their files are written in.
    pub enums_declared: Vec<String>,
}

impl Diff {
    /// True when no variant found anything: there is nothing to migrate.
    pub fn is_empty(&self) -> bool {
        self.create.0.is_empty()
            && self.rename.0.is_empty()
            && self.update.0.is_empty()
            && self.delete.0.is_empty()
    }

    /// True when a renamed table changes otherwise: what its rename brings
    /// along (`named_after_it`) is not looked at.
    pub(crate) fn touches_beside_its_name(&self, table: &str) -> bool {
        Self {
            rename: self.rename.of_table(table).beside_its_name(),
            delete: DeleteAnswer(of_table(&self.delete.0, table)).beside_its_name(),
            ..self.clone()
        }
        .touches(table)
    }

    /// True when a variant found something in the table `table`: a column,
    /// a key or an index. The table itself, created, renamed or dropped, is
    /// not looked at.
    pub(crate) fn touches(&self, table: &str) -> bool {
        self.rename
            .0
            .iter()
            .any(|(_, couple)| couple.in_table(table))
            || self
                .create
                .0
                .iter()
                .any(|(_, couple)| couple.in_table(table))
            || self
                .update
                .0
                .iter()
                .any(|(_, couple)| couple.in_table(table))
            || self
                .delete
                .0
                .iter()
                .any(|(_, couple)| couple.in_table(table))
    }
}
