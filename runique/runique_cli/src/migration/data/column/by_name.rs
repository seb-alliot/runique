use indexmap::IndexMap;

use crate::migration::{
    builder_data::read::treat::db_columns,
    types::{ParsedColumn, ParsedSchema},
};

/// The columns of a table that exist in the database, by name and in the
/// order the table has them: what is written for them follows that order.
pub(crate) type Columns<'a> = IndexMap<&'a str, &'a ParsedColumn>;

pub(crate) fn by_name(schema: &ParsedSchema) -> Columns<'_> {
    db_columns(schema)
        .into_iter()
        .map(|c| (c.name.as_str(), c))
        .collect()
}
