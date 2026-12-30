use runique_dsl::ast::{IndexMethod, IndexTest};

/// A parsed table index.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParsedIndex {
    pub name: String,
    pub columns: Vec<String>,
    pub unique: bool,
    /// What a row must pass to be in the index; all of them are when it is
    /// empty.
    pub condition: Vec<ParsedCondition>,
    /// The search it serves; `None` for an index that sorts and compares.
    pub method: Option<IndexMethod>,
}

/// One test of the condition of an index, on a column.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedCondition {
    pub column: String,
    pub test: IndexTest,
}

impl ParsedIndex {
    /// Whether the index holds every row, by the value of its columns: what
    /// makes a key fast to follow and a group of columns unique.
    pub(crate) fn is_plain(&self) -> bool {
        self.condition.is_empty() && self.method.is_none()
    }

    /// The index with its columns named by `now`, those of its condition
    /// too.
    pub(crate) fn with_columns(&self, now: impl Fn(&str) -> String) -> Self {
        Self {
            columns: self.columns.iter().map(|name| now(name)).collect(),
            condition: self
                .condition
                .iter()
                .map(|condition| ParsedCondition {
                    column: now(&condition.column),
                    test: condition.test.clone(),
                })
                .collect(),
            ..self.clone()
        }
    }

    /// Whether the index is on `column`, or tests it.
    pub(super) fn names(&self, column: &str) -> bool {
        self.columns.iter().any(|name| name == column)
            || self
                .condition
                .iter()
                .any(|condition| condition.column == column)
    }
}
