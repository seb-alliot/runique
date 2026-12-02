//! Update 1: what the finds found.
use super::Update;
use crate::migration::builder_data::read::apply::compared::{compared_extensions, compared_tables};
use crate::migration::{
    builder_data::{read::ReadState, rename::RenameFound},
    data::{
        column::{self, update::UpdateColumn},
        enum_column::{self, update::UpdateEnumColumn},
    },
    types::{ParsedColumn, ParsedSchema},
};

/// What the finds found to redefine.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateFound(pub Vec<Update>);

impl UpdateFound {
    /// Everything redefined in the run, from what the read handed over:
    /// the columns of each table that has a snapshot, and those of the
    /// extended framework tables. `renamed` is what the variant `rename`
    /// found: a renamed column is compared to what it was under its former
    /// name.
    pub(crate) fn collect(state: &ReadState, renamed: &RenameFound) -> Self {
        let mut found = Vec::new();
        for (previous, current) in compared_tables(state, &renamed.tables()) {
            let renamed = renamed.in_table(&current.table_name);
            found.extend(Self::collect_columns(&previous, current, &renamed).0);
        }
        for (previous, block) in compared_extensions(state) {
            if let Some(previous) = previous {
                let renamed = renamed.in_table(&block.table_name);
                found.extend(Self::collect_columns(previous, &block, &renamed).0);
            }
        }
        Self(found)
    }

    /// What is redefined in the columns of a table, `previous` being its
    /// snapshot and `current` its model: the columns both have, and whose
    /// definition changed; among them, the one that enters an enum or
    /// leaves it is its own couple. `renamed` is what the variant `rename`
    /// found in the table: a renamed column is compared to what it was
    /// under its former name.
    pub fn collect_columns(
        previous: &ParsedSchema,
        current: &ParsedSchema,
        renamed: &RenameFound,
    ) -> Self {
        let (prev_cols, curr_cols) = (column::by_name(previous), column::by_name(current));
        Self(
            column::update::find(
                &current.table_name,
                &prev_cols,
                &curr_cols,
                &renamed.columns(),
            )
            .into_iter()
            .map(|updated| match enum_column::update::find(&updated) {
                Some(in_enum) => Update::EnumColumn(in_enum),
                None => Update::Column(updated),
            })
            .collect(),
        )
    }

    /// The columns redefined.
    pub fn columns(&self) -> Vec<UpdateColumn> {
        super::columns(self.0.iter())
    }

    /// The columns that enter an enum or leave it.
    pub fn enum_columns(&self) -> Vec<UpdateEnumColumn> {
        super::enum_columns(self.0.iter())
    }

    /// Every column of `table` found, as it was and as it is.
    pub(crate) fn modified(&self, table: &str) -> Vec<(ParsedColumn, ParsedColumn)> {
        super::modified(self.0.iter(), table)
    }
}
