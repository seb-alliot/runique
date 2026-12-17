//! A table: created with its columns, its primary key and its inline keys;
//! renamed; rebuilt; dropped.
pub(crate) mod create;
pub(crate) mod delete;
mod parsed_schema;
pub(crate) mod rebuild;
pub(crate) mod rename;

pub use parsed_schema::ParsedSchema;

#[cfg(test)]
pub(crate) fn sample_table(name: &str) -> ParsedSchema {
    ParsedSchema {
        table_name: name.into(),
        ..ParsedSchema::default()
    }
}
