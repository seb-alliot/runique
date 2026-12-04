//! Delete 2: each couple with its place.
use super::{Delete, DeleteFound};
use crate::migration::data::Order;

/// The couples the finds found, each with when it runs.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DeletePlaced(pub Vec<(Order, Delete)>);

impl DeleteFound {
    /// Gives each couple its place, by its type.
    pub fn treat(self) -> DeletePlaced {
        DeletePlaced(
            self.0
                .into_iter()
                .map(|couple| (place(&couple), couple))
                .collect(),
        )
    }
}

/// When `couple` runs.
fn place(couple: &Delete) -> Order {
    match couple {
        Delete::Table(_) => Order::DeleteTable,
        Delete::Column(_) => Order::DeleteColumns,
        Delete::Key(_) => Order::DeleteKeys,
        Delete::Index(_) => Order::DeleteIndexes,
        Delete::EnumType(_) => Order::DeleteEnumTypes,
        Delete::EnumValue(_) => Order::DeleteEnumValues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::{
            column::{delete::DeleteColumn, sample_column},
            enum_type::delete::DeleteEnumType,
            enum_value::delete::DeleteEnumValue,
            index::{delete::DeleteIndex, sample_index},
            key::{delete::DeleteKey, sample_key},
            table::delete::DeleteTable,
        },
        types::{KeySupport, ParsedSchema},
    };

    #[test]
    fn each_couple_is_given_its_place_and_goes_through_to_the_answer() {
        let value = Delete::EnumValue(DeleteEnumValue {
            enum_name: "genre".into(),
            value: "Essai".into(),
            change_to: None,
        });
        let kind = Delete::EnumType(DeleteEnumType {
            name: "genre".into(),
            values: vec!["Roman".into()],
        });
        let column = Delete::Column(DeleteColumn {
            table: "books".into(),
            column: sample_column("title"),
        });
        let table = Delete::Table(DeleteTable {
            table: ParsedSchema {
                table_name: "books".into(),
                ..ParsedSchema::default()
            },
        });
        let key = Delete::Key(DeleteKey {
            table: "books".into(),
            key: sample_key(),
            named_for: "books".into(),
        });
        let index = Delete::Index(DeleteIndex {
            table: "books".into(),
            index: sample_index("idx_books_title", "title"),
            named_for: "books".into(),
        });
        let placed = DeleteFound(vec![
            value.clone(),
            kind.clone(),
            column.clone(),
            table.clone(),
            key.clone(),
            index.clone(),
        ])
        .treat();
        let expected = [
            (Order::DeleteEnumValues, value),
            (Order::DeleteEnumTypes, kind),
            (Order::DeleteColumns, column),
            (Order::DeleteTable, table),
            (Order::DeleteKeys, key),
            (Order::DeleteIndexes, index),
        ];
        assert_eq!(placed.0, expected);
        // Under SQLite, the key taken off a table that stays stops the run.
        assert!(placed.clone().validate(KeySupport::Refused).is_err());
        assert_eq!(
            placed.validate(KeySupport::InPlace).unwrap().apply().0,
            expected
        );
        assert!(
            DeleteFound::default()
                .treat()
                .validate(KeySupport::Refused)
                .unwrap()
                .apply()
                .0
                .is_empty()
        );
    }
}
