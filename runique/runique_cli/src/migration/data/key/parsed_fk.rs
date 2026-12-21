use super::fk_constraint_name;
use crate::migration::types::FkAction;

/// A parsed foreign key constraint.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedFk {
    pub from_column: String,
    pub to_table: String,
    pub to_column: String,
    /// The other columns of a key of several, each with the one it refers to.
    pub more_columns: Vec<(String, String)>,
    pub on_delete: FkAction,
    pub on_update: FkAction,
    /// The name the model gives it (`as "name"`); without one, it is built
    /// from its tables and its columns ([`ParsedFk::name_in`]).
    pub name: Option<String>,
}

impl ParsedFk {
    /// Each column of the key, with the one it refers to.
    pub fn columns(&self) -> impl Iterator<Item = (&str, &str)> {
        std::iter::once((self.from_column.as_str(), self.to_column.as_str())).chain(
            self.more_columns
                .iter()
                .map(|(from, to)| (from.as_str(), to.as_str())),
        )
    }

    /// Its own columns, in its order.
    pub(crate) fn from_columns(&self) -> Vec<&str> {
        self.columns().map(|(from, _)| from).collect()
    }

    /// The columns it refers to, in its order.
    pub(crate) fn to_columns(&self) -> Vec<&str> {
        self.columns().map(|(_, to)| to).collect()
    }

    /// Whether it refers to several columns by their names, not to a primary
    /// key of one column.
    pub(crate) fn has_several_columns(&self) -> bool {
        !self.more_columns.is_empty()
    }

    /// Its name in the database, `table` being the table it belongs to.
    pub(crate) fn name_in(&self, table: &str) -> String {
        self.name.clone().unwrap_or_else(|| {
            fk_constraint_name(table, &self.from_columns().join("_"), &self.to_table)
        })
    }
}
