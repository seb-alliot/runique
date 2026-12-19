//! Rename 4: the answer, handed to the orchestrator.
use super::{Rename, validate::RenameChecked};
use crate::migration::data::{
    Order, column::rename::RenameColumn, enum_type::rename::RenameEnumType,
    enum_value::rename::RenameEnumValue, index::rename::RenameIndex, key::rename::RenameKey,
    table::rename::RenameTable,
};
use crate::migration::utils::{Couple, couples_where};

/// Each couple with its place: what the orchestrator writes its files from.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RenameAnswer(pub Vec<(Order, Rename)>);

impl RenameChecked {
    /// Hands the couples over.
    pub fn apply(self) -> RenameAnswer {
        RenameAnswer(self.0)
    }
}

impl RenameAnswer {
    /// The couples, without their place.
    fn couples(&self) -> impl Iterator<Item = &Rename> {
        self.0.iter().map(|(_, couple)| couple)
    }

    /// The tables renamed.
    pub fn tables(&self) -> Vec<RenameTable> {
        super::tables(self.couples())
    }

    /// The columns renamed.
    pub fn columns(&self) -> Vec<RenameColumn> {
        super::columns(self.couples())
    }

    /// The keys renamed.
    pub fn keys(&self) -> Vec<RenameKey> {
        super::keys(self.couples())
    }

    /// The keys renamed, to give each where it points while its migration
    /// runs.
    pub(crate) fn keys_mut(&mut self) -> impl Iterator<Item = &mut RenameKey> {
        self.0.iter_mut().filter_map(|(_, couple)| match couple {
            Rename::Key(renamed) => Some(renamed),
            Rename::Table(_)
            | Rename::Column(_)
            | Rename::Index(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => None,
        })
    }

    /// The couples of the table `table`, under its new name: the file of
    /// that table is written from them.
    pub fn of_table(&self, table: &str) -> Self {
        Self(couples_where(&self.0, |couple| match couple {
            Rename::Table(found) => found.to == table,
            Rename::Column(_)
            | Rename::Key(_)
            | Rename::Index(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => couple.in_table(table),
        }))
    }

    /// What takes another name because the table does: its indexes and its
    /// keys.
    pub(crate) fn named_after_it(&self) -> Self {
        Self(couples_where(&self.0, |couple| {
            matches!(couple, Rename::Index(_) | Rename::Key(_))
        }))
    }

    /// What is renamed in a table beside its name: its columns.
    pub(crate) fn beside_its_name(&self) -> Self {
        Self(couples_where(&self.0, |couple| {
            matches!(couple, Rename::Column(_))
        }))
    }

    /// The indexes renamed, to give each the name it waits under.
    pub(crate) fn indexes_mut(&mut self) -> impl Iterator<Item = &mut RenameIndex> {
        self.0.iter_mut().filter_map(|(_, couple)| match couple {
            Rename::Index(renamed) => Some(renamed),
            Rename::Table(_)
            | Rename::Column(_)
            | Rename::Key(_)
            | Rename::EnumType(_)
            | Rename::EnumValue(_) => None,
        })
    }

    /// The indexes renamed.
    pub fn indexes(&self) -> Vec<RenameIndex> {
        super::indexes(self.couples())
    }

    /// The enum types renamed.
    pub fn enum_types(&self) -> Vec<RenameEnumType> {
        super::enum_types(self.couples())
    }

    /// The values renamed in the enum `enum_name`.
    pub fn enum_values(&self, enum_name: &str) -> Vec<RenameEnumValue> {
        super::enum_values(self.couples(), enum_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::key::{RenamedKey, sample_key};

    fn renamed_key(table: &str) -> RenameKey {
        RenameKey {
            table: table.into(),
            key: RenamedKey {
                old_name: "old_author_id_authors_fkey".into(),
                name: format!("{table}_author_id_authors_fkey"),
                old_target: "authors".into(),
                key: sample_key(),
                target_at_run: "authors".into(),
            },
        }
    }

    fn value(enum_name: &str, from: &str, to: &str) -> RenameEnumValue {
        RenameEnumValue {
            enum_name: enum_name.into(),
            from: from.into(),
            to: to.into(),
            places: Vec::new(),
        }
    }

    fn answer() -> RenameAnswer {
        RenameAnswer(vec![
            (
                Order::RenameTable,
                Rename::Table(RenameTable {
                    from: "a".into(),
                    to: "b".into(),
                }),
            ),
            (Order::RenameKeys, Rename::Key(renamed_key("first"))),
            (
                Order::RenameColumns,
                Rename::Column(RenameColumn {
                    table: "b".into(),
                    from: "x".into(),
                    to: "y".into(),
                }),
            ),
            (Order::RenameKeys, Rename::Key(renamed_key("second"))),
            (
                Order::RenameEnumTypes,
                Rename::EnumValue(value("mood", "Sad", "Blue")),
            ),
            (
                Order::RenameEnumTypes,
                Rename::EnumValue(value("kind", "Big", "Large")),
            ),
        ])
    }

    // Only the keys are handed over, each by reference: writing through them
    // changes the answer, and nothing else in it.
    #[test]
    fn the_keys_are_handed_over_to_be_written_to() {
        let mut found = answer();
        let tables: Vec<String> = found.keys_mut().map(|key| key.table.clone()).collect();
        assert_eq!(tables, ["first", "second"]);

        for key in found.keys_mut() {
            key.key.target_at_run = "moved".into();
        }
        let after = found.keys();
        assert_eq!(after.len(), 2);
        assert!(after.iter().all(|key| key.key.target_at_run == "moved"));
        let mut expected = answer();
        for key in expected.keys_mut() {
            key.key.target_at_run = "moved".into();
        }
        assert_eq!(found, expected);
        assert_eq!(found.tables(), answer().tables());
        assert_eq!(found.columns(), answer().columns());
    }

    #[test]
    fn an_answer_without_a_key_hands_over_none() {
        let mut found = RenameAnswer(vec![(
            Order::RenameTable,
            Rename::Table(RenameTable {
                from: "a".into(),
                to: "b".into(),
            }),
        )]);
        assert_eq!(found.keys_mut().count(), 0);
        assert_eq!(RenameAnswer::default().keys_mut().count(), 0);
    }

    // The values of an enum are those of that enum only.
    #[test]
    fn the_values_renamed_are_those_of_the_enum_asked() {
        let found = answer();
        assert_eq!(found.enum_values("mood"), [value("mood", "Sad", "Blue")]);
        assert_eq!(found.enum_values("kind"), [value("kind", "Big", "Large")]);
        assert!(found.enum_values("other").is_empty());
    }
}
