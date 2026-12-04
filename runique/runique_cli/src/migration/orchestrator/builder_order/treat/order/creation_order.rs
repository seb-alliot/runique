use std::collections::BTreeMap;

use super::dependency_order::dependency_order;
use crate::migration::types::ParsedSchema;

/// `tables` in the order they are created: a table comes after the ones its
/// keys point to (`dependency_order`). `schema_of` gives the table a couple
/// holds.
pub(crate) fn creation_order<T>(tables: Vec<T>, schema_of: impl Fn(&T) -> &ParsedSchema) -> Vec<T> {
    let names = dependency_order(
        &tables
            .iter()
            .map(|table| {
                let schema = schema_of(table);
                (
                    schema.table_name.as_str(),
                    schema
                        .foreign_keys
                        .iter()
                        .map(|key| key.to_table.as_str())
                        .collect(),
                )
            })
            .collect::<Vec<(&str, Vec<&str>)>>(),
    );
    let mut by_name: BTreeMap<String, T> = tables
        .into_iter()
        .map(|table| (schema_of(&table).table_name.clone(), table))
        .collect();
    names
        .iter()
        .filter_map(|name| by_name.remove(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{data::table::delete::DeleteTable, types::ParsedFk};

    fn table(name: &str, targets: &[&str]) -> DeleteTable {
        DeleteTable {
            table: ParsedSchema {
                table_name: name.into(),
                foreign_keys: targets
                    .iter()
                    .map(|target| ParsedFk {
                        from_column: format!("{target}_id"),
                        to_table: (*target).to_string(),
                        to_column: "id".into(),
                        ..crate::migration::data::key::sample_key()
                    })
                    .collect(),
                ..ParsedSchema::default()
            },
        }
    }

    #[test]
    fn the_couples_come_back_whole_in_the_order_of_their_keys() {
        let (child, parent) = (table("a_child", &["z_parent"]), table("z_parent", &[]));
        assert_eq!(
            creation_order(vec![child.clone(), parent.clone()], |couple| &couple.table),
            [parent, child]
        );
        assert!(creation_order(Vec::<DeleteTable>::new(), |couple| &couple.table).is_empty());
    }
}
