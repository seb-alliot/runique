//! Rename 2: each couple with its place.
use super::{Rename, RenameFound};
use crate::migration::{data::Order, utils::placed};

/// The couples the finds found, each with when it runs.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RenamePlaced(pub Vec<(Order, Rename)>);

impl RenameFound {
    /// Gives each couple its place, by its type.
    pub fn treat(self) -> RenamePlaced {
        RenamePlaced(placed(self.0, place))
    }
}

impl RenamePlaced {
    /// The couples, without their place.
    pub(super) fn couples(&self) -> impl Iterator<Item = &Rename> {
        self.0.iter().map(|(_, couple)| couple)
    }
}

/// When `couple` runs.
fn place(couple: &Rename) -> Order {
    match couple {
        Rename::Table(_) => Order::RenameTable,
        Rename::Column(_) => Order::RenameColumns,
        Rename::Key(_) => Order::RenameKeys,
        Rename::Index(_) => Order::RenameIndexes,
        Rename::EnumType(_) => Order::RenameEnumTypes,
        Rename::EnumValue(_) => Order::RenameEnumValues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::{
            column::rename::RenameColumn,
            enum_type::rename::RenameEnumType,
            enum_value::rename::RenameEnumValue,
            index::{rename::RenameIndex, sample_index},
            key::{rename::RenameKey, sample_key},
            table::rename::RenameTable,
        },
        types::RenamedKey,
    };

    #[test]
    fn each_couple_is_given_its_place_and_goes_through_to_the_answer() {
        let (kind, value) = (
            Rename::EnumType(RenameEnumType {
                from: "genre".into(),
                to: "category".into(),
            }),
            Rename::EnumValue(RenameEnumValue {
                enum_name: "category".into(),
                from: "Roman".into(),
                to: "Novel".into(),
                places: Vec::new(),
            }),
        );
        let column = Rename::Column(RenameColumn {
            table: "books".into(),
            from: "title".into(),
            to: "name".into(),
        });
        let table = Rename::Table(RenameTable {
            from: "shelf".into(),
            to: "books".into(),
        });
        let key = Rename::Key(RenameKey {
            table: "books".into(),
            key: RenamedKey {
                old_name: "shelf_author_id_authors_fkey".into(),
                name: "books_author_id_authors_fkey".into(),
                old_target: "authors".into(),
                key: sample_key(),
                target_at_run: "authors".into(),
            },
        });
        let index = Rename::Index(RenameIndex {
            table: "books".into(),
            from: sample_index("idx_shelf_title", "title"),
            to: sample_index("idx_books_title", "title"),
        });
        let placed = RenameFound(vec![
            value.clone(),
            kind.clone(),
            column.clone(),
            table.clone(),
            key.clone(),
            index.clone(),
        ])
        .treat();
        let expected = [
            (Order::RenameEnumValues, value),
            (Order::RenameEnumTypes, kind),
            (Order::RenameColumns, column),
            (Order::RenameTable, table),
            (Order::RenameKeys, key),
            (Order::RenameIndexes, index),
        ];
        assert_eq!(placed.0, expected);
        assert_eq!(placed.validate().unwrap().apply().0, expected);
        assert!(
            RenameFound::default()
                .treat()
                .validate()
                .unwrap()
                .apply()
                .0
                .is_empty()
        );
    }

    // Two tables can't both come from one: the validation refuses them, by
    // the three names.
    #[test]
    fn two_tables_changed_from_one_are_refused_by_the_validation() {
        let rename = |to: &str| {
            Rename::Table(RenameTable {
                from: "shop".into(),
                to: to.into(),
            })
        };
        let error = RenameFound(vec![rename("bakery"), rename("pastry")])
            .treat()
            .validate()
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            runique_i18n::tf(
                runique_i18n::keys::cli::makemigrations::error::RENAMED_TWICE,
                &["shop", "bakery", "pastry"]
            )
        );
    }
}
