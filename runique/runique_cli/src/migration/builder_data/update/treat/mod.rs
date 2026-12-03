//! Update 2: each couple with its place.
use super::{Update, UpdateFound};
use crate::migration::data::Order;

/// The couples the finds found, each with when it runs; the changed
/// primary keys go through as they were found, a refusal has no place.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdatePlaced {
    pub couples: Vec<(Order, Update)>,
    pub primary_keys: Vec<String>,
}

impl UpdateFound {
    /// Gives each couple its place, by its type.
    pub fn treat(self) -> UpdatePlaced {
        UpdatePlaced {
            couples: self
                .couples
                .into_iter()
                .map(|couple| (place(&couple), couple))
                .collect(),
            primary_keys: self.primary_keys,
        }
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
        let placed = UpdateFound {
            couples: vec![column.clone(), in_enum.clone()],
            primary_keys: Vec::new(),
        }
        .treat();
        let expected = [
            (Order::ModifyColumns, column),
            (Order::ModifyColumns, in_enum),
        ];
        assert_eq!(placed.couples, expected);
        assert_eq!(placed.validate().unwrap().apply().0, expected);
        assert!(
            UpdateFound::default()
                .treat()
                .validate()
                .unwrap()
                .apply()
                .0
                .is_empty()
        );
    }

    // A changed primary key goes through the treatment as it was found,
    // and the validation refuses it, naming each table.
    #[test]
    fn a_changed_primary_key_is_refused_by_the_validation() {
        let changed = vec!["  books: id (integer) -> code (uuid)".to_string()];
        let placed = UpdateFound {
            couples: Vec::new(),
            primary_keys: changed.clone(),
        }
        .treat();
        assert_eq!(placed.primary_keys, changed);
        assert_eq!(
            placed.validate().unwrap_err().to_string(),
            runique_i18n::tf(
                runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
                &[changed.join("\n")]
            )
        );
    }
}
