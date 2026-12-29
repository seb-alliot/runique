use crate::migration::{
    builder_data::create::Create,
    data::{index, key},
};

/// One line per key or index created whose name is too long for the
/// database: those added to a table that stays, and those of a table that
/// is created.
pub(crate) fn long_names<'a>(couples: impl Iterator<Item = &'a Create>) -> Vec<String> {
    couples
        .flat_map(|couple| -> Vec<String> {
            match couple {
                Create::Table(created) => {
                    let table = &created.table;
                    table
                        .foreign_keys
                        .iter()
                        .filter_map(|key| key::create::check(&table.table_name, key))
                        .chain(table.indexes.iter().filter_map(index::create::check))
                        .collect()
                }
                Create::Key(created) => key::create::check(&created.table, &created.key)
                    .into_iter()
                    .collect(),
                Create::Index(created) => {
                    index::create::check(&created.index).into_iter().collect()
                }
                Create::Column(_)
                | Create::EnumType(_)
                | Create::EnumValue(_)
                | Create::Extension(_) => Vec::new(),
            }
        })
        .collect()
}
