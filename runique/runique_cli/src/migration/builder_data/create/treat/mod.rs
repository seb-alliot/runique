//! Create 2: each couple with its place.
use super::{Create, CreateFound};
use crate::migration::data::Order;

/// The couples the finds found, each with when it runs.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CreatePlaced(pub Vec<(Order, Create)>);

impl CreateFound {
    /// Gives each couple its place, by its type.
    pub fn treat(self) -> CreatePlaced {
        CreatePlaced(
            self.0
                .into_iter()
                .map(|couple| (place(&couple), couple))
                .collect(),
        )
    }
}

/// When `couple` runs.
fn place(couple: &Create) -> Order {
    match couple {
        Create::Table(_) => Order::CreateTable,
        Create::Column(_) => Order::CreateColumns,
        Create::Key(_) => Order::CreateKeys,
        Create::Index(_) => Order::CreateIndexes,
        Create::EnumType(_) => Order::CreateEnumTypes,
        Create::EnumValue(_) => Order::CreateEnumValues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::{
            column::{create::CreateColumn, sample_column},
            enum_type::create::CreateEnumType,
            enum_value::create::CreateEnumValue,
            index::{create::CreateIndex, sample_index},
            key::{create::CreateKey, sample_key},
            table::create::CreateTable,
        },
        types::{KeySupport, ParsedSchema},
    };

    #[test]
    fn each_couple_is_given_its_place_and_goes_through_to_the_answer() {
        let (kind, value) = (
            Create::EnumType(CreateEnumType {
                name: "genre".into(),
                values: vec!["Roman".into()],
            }),
            Create::EnumValue(CreateEnumValue {
                enum_name: "genre".into(),
                value: "Essai".into(),
            }),
        );
        let column = Create::Column(CreateColumn {
            table: "books".into(),
            column: sample_column("title"),
        });
        let table = Create::Table(CreateTable {
            table: ParsedSchema {
                table_name: "books".into(),
                ..ParsedSchema::default()
            },
        });
        let key = Create::Key(CreateKey {
            table: "books".into(),
            key: sample_key(),
        });
        let index = Create::Index(CreateIndex {
            table: "books".into(),
            index: sample_index("idx_books_title", "title"),
        });
        let placed = CreateFound(vec![
            value.clone(),
            kind.clone(),
            column.clone(),
            table.clone(),
            key.clone(),
            index.clone(),
        ])
        .treat();
        let expected = [
            (Order::CreateEnumValues, value),
            (Order::CreateEnumTypes, kind),
            (Order::CreateColumns, column),
            (Order::CreateTable, table),
            (Order::CreateKeys, key),
            (Order::CreateIndexes, index),
        ];
        assert_eq!(placed.0, expected);
        // Under SQLite, the key added to an existing table stops the run.
        assert!(placed.clone().validate(KeySupport::Refused).is_err());
        assert_eq!(
            placed.validate(KeySupport::InPlace).unwrap().apply().0,
            expected
        );
        assert!(
            CreateFound::default()
                .treat()
                .validate(KeySupport::Refused)
                .unwrap()
                .apply()
                .0
                .is_empty()
        );
    }
}
