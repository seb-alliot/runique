use super::{
    definition::Tables,
    statement::{NameChange, Read},
};

/// A table as it is now, with what it was before the migration: `None` for
/// one the migration created.
#[derive(Clone, Debug)]
pub(super) struct Followed {
    pub(super) name: String,
    pub(super) before: Option<String>,
    /// (its name, the one it had): `None` for a column the migration added.
    pub(super) columns: Vec<(String, Option<String>)>,
}

#[derive(Clone, Debug)]
pub(super) struct Names(pub(super) Vec<Followed>);

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

impl Names {
    /// Every name of `tables` is the one it had.
    pub(super) fn of(tables: &Tables) -> Self {
        Self(
            tables
                .iter()
                .map(|(name, definition)| Followed {
                    name: name.clone(),
                    before: Some(name.clone()),
                    columns: definition
                        .columns
                        .iter()
                        .map(|(column, _)| (column.clone(), Some(column.clone())))
                        .collect(),
                })
                .collect(),
        )
    }

    /// Two tables may differ by case only: the exact name comes first.
    fn position(&self, name: &str) -> Option<usize> {
        self.0
            .iter()
            .position(|table| table.name == name)
            .or_else(|| self.0.iter().position(|table| same(&table.name, name)))
    }

    /// Follows a statement that ran. `None` when it names something that is
    /// not there: a statement before it was not seen.
    pub(super) fn follow(&mut self, statement: &Read) -> Option<()> {
        match statement {
            Read::Nothing | Read::Rows(_) => {}
            // With `IF NOT EXISTS`, a table already there stays as it is.
            Read::CreateTable { table, columns } => {
                if self.position(table).is_none() {
                    self.0.push(Followed {
                        name: table.clone(),
                        before: None,
                        columns: columns.iter().map(|name| (name.clone(), None)).collect(),
                    });
                }
            }
            Read::DropTables(tables) => {
                for table in tables {
                    if let Some(at) = self.position(table) {
                        self.0.remove(at);
                    }
                }
            }
            Read::RenameTables(renames) => {
                for (from, to) in renames {
                    let at = self.position(from)?;
                    self.0[at].name.clone_from(to);
                }
            }
            Read::AlterTable { table, changes } => {
                let at = self.position(table)?;
                self.0[at].change(changes)?;
            }
        }
        Some(())
    }

    /// Whether these are the tables of the database, and their columns.
    pub(super) fn are_those_of(&self, tables: &Tables) -> bool {
        self.0.len() == tables.len()
            && tables.iter().all(|(name, definition)| {
                self.position(name).is_some_and(|at| {
                    let known = &self.0[at].columns;
                    known.len() == definition.columns.len()
                        && definition
                            .columns
                            .iter()
                            .all(|(column, _)| known.iter().any(|(name, _)| same(name, column)))
                })
            })
    }

    /// The table that had the name `before`.
    pub(super) fn now(&self, before: &str) -> Option<&Followed> {
        self.0
            .iter()
            .find(|table| table.before.as_deref() == Some(before))
    }

    /// The table `name` as it is now.
    pub(super) fn named(&self, name: &str) -> Option<&Followed> {
        self.position(name).map(|at| &self.0[at])
    }
}

impl Followed {
    /// The changes of one statement all name the columns as they were before
    /// it.
    fn change(&mut self, changes: &[NameChange]) -> Option<()> {
        let mut after: Vec<Option<(String, Option<String>)>> =
            self.columns.iter().cloned().map(Some).collect();
        let mut added = Vec::new();
        for change in changes {
            let position = |name: &str| self.columns.iter().position(|(held, _)| same(held, name));
            match change {
                NameChange::Added(name) => added.push((name.clone(), None)),
                NameChange::Dropped(name) => after[position(name)?] = None,
                NameChange::Renamed(from, to) => {
                    after[position(from)?].as_mut()?.0.clone_from(to);
                }
                NameChange::TableRenamed(name) => self.name.clone_from(name),
            }
        }
        self.columns = after.into_iter().flatten().chain(added).collect();
        Some(())
    }

    /// The name the column that was `before` has now.
    pub(super) fn column_now(&self, before: &str) -> Option<&str> {
        self.columns
            .iter()
            .find(|(_, held)| held.as_deref() == Some(before))
            .map(|(name, _)| name.as_str())
    }
}
