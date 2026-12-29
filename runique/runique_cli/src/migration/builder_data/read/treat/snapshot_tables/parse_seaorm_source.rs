use crate::{migration::builder_data::read::treat::*, utils::Refusal};

/// Parses a generated SeaORM migration snapshot's `up()` function and rebuilds
/// its [`ParsedSchema`] (table name, primary key, columns, FKs, indexes) by
/// walking the method-call chains passed to `.table()`, `.col()`, `.foreign_key()`,
/// `.create_foreign_key()`, `.index()` and `.create_index()`. Fails only if no
/// table name could be extracted.
pub fn parse_seaorm_source(source: &str) -> Result<ParsedSchema> {
    let file = syn::parse_str::<syn::File>(source).map_err(|e| {
        anyhow::Error::new(Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::PARSE_ERROR,
            [e],
        ))
    })?;
    let mut visitor = SeaOrmVisitor::new();
    visitor.visit_file(&file);
    let table_name = visitor.table_name.ok_or_else(|| {
        anyhow::Error::new(Refusal::bare(
            runique_i18n::keys::cli::makemigrations::error::CANNOT_EXTRACT_TABLE_NAME,
        ))
    })?;
    // The columns of a table are written as one chain, `.col(a).col(b)`,
    // whose outermost call is the last one: the visitor meets them last
    // first. Put back in the order of the file, the one of the model.
    let mut columns = visitor.columns;
    columns.reverse();
    Ok(ParsedSchema {
        table_name,
        primary_key: visitor.primary_key,
        key_columns: visitor.key_columns,
        columns,
        foreign_keys: visitor.foreign_keys,
        indexes: visitor.indexes,
        extensions: visitor.extensions,
    })
}
