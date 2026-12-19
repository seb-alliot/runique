use sea_query::{Alias, Expr, ExprTrait};
use serde::{Deserialize, Serialize};

use crate::migration::{
    data::{column::create::typed_value, enum_type::type_name},
    types::{ColumnType, ParsedColumn},
};

/// A value typed for `migration down`, with what it is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct GivenValue {
    /// The migration that asks for it.
    pub(crate) migration: String,
    /// The table of the column, or the enum.
    pub(crate) owner: String,
    /// The column to fill, or the value that leaves the enum.
    pub(crate) item: String,
    /// The value, as it was typed.
    pub(crate) value: String,
    /// The type of the column, by its name.
    column_type: Option<String>,
    /// The type of its enum, when it has one.
    enum_type: Option<String>,
}

impl GivenValue {
    /// What the empty rows of `column` take, a column of `kind`: its type,
    /// and the name of its enum.
    pub(crate) fn to_column(
        migration: &str,
        table: &str,
        column: &str,
        kind: (ColumnType, Option<&str>),
        value: &str,
    ) -> Self {
        let (column_type, enum_name) = kind;
        Self {
            migration: migration.to_string(),
            owner: table.to_string(),
            item: column.to_string(),
            value: value.to_string(),
            column_type: Some(column_type.as_str().to_string()),
            enum_type: enum_name.map(type_name),
        }
    }

    /// What the rows on `leaving` take, a value that leaves the enum `name`.
    pub(crate) fn to_enum_rows(migration: &str, name: &str, leaving: &str, value: &str) -> Self {
        Self {
            migration: migration.to_string(),
            owner: name.to_string(),
            item: leaving.to_string(),
            value: value.to_string(),
            column_type: None,
            enum_type: None,
        }
    }

    /// The value in the type of its column; `None` when the column doesn't
    /// take it.
    pub(crate) fn expression(&self) -> Option<Expr> {
        if let Some(name) = &self.enum_type {
            return Some(Expr::val(self.value.as_str()).as_enum(Alias::new(name)));
        }
        let column = ParsedColumn {
            col_type: ColumnType::from_name(self.column_type.as_deref()?)?,
            ..ParsedColumn::default()
        };
        typed_value(&column, &self.value).map(Expr::val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_used_in_the_type_of_its_column() {
        let given =
            |kind, value: &str| GivenValue::to_column("m1", "books", "c", kind, value).expression();
        assert_eq!(
            given((ColumnType::Integer, None), "5"),
            Some(Expr::val(5i64))
        );
        assert_eq!(
            given((ColumnType::Boolean, None), "true"),
            Some(Expr::val(true))
        );
        assert_eq!(given((ColumnType::Integer, None), "five"), None);
        assert_eq!(
            given((ColumnType::String, Some("Genre")), "Roman"),
            Some(Expr::val("Roman").as_enum(Alias::new("genre")))
        );
    }
}
