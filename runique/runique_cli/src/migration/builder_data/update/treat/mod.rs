//! Update 2: each couple with its place.
use super::{Update, UpdateFound};
use crate::migration::data::Order;

/// The couples the finds found, each with when it runs.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdatePlaced(pub Vec<(Order, Update)>);

impl UpdateFound {
    /// Gives each couple its place, by its type.
    pub fn treat(self) -> UpdatePlaced {
        UpdatePlaced(
            self.0
                .into_iter()
                .map(|couple| (place(&couple), couple))
                .collect(),
        )
    }
}

/// When `couple` runs.
fn place(couple: &Update) -> Order {
    match couple {
        Update::Column(_) | Update::EnumColumn(_) => Order::ModifyColumns,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::data::{
        column::{sample_column, update::UpdateColumn},
        enum_column::update::UpdateEnumColumn,
    };

    #[test]
    fn each_couple_is_given_its_place_and_goes_through_to_the_answer() {
        let column = Update::Column(UpdateColumn {
            table: "books".into(),
            name: "title".into(),
            from: sample_column("title"),
            to: sample_column("title"),
        });
        let in_enum = Update::EnumColumn(UpdateEnumColumn {
            table: "books".into(),
            column: "kind".into(),
            enum_name: "genre".into(),
            from: sample_column("kind"),
            to: sample_column("kind"),
        });
        let placed = UpdateFound(vec![column.clone(), in_enum.clone()]).treat();
        let expected = [
            (Order::ModifyColumns, column),
            (Order::ModifyColumns, in_enum),
        ];
        assert_eq!(placed.0, expected);
        assert_eq!(placed.validate().apply().0, expected);
        assert!(
            UpdateFound::default()
                .treat()
                .validate()
                .apply()
                .0
                .is_empty()
        );
    }
}
