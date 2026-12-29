use crate::{migration::builder_data::read::collect_data::snapshots::*, utils::Refusal};

/// Reads a snapshot/migration file from disk and parses it into a `ParsedSchema`.
pub fn parse_create_file(path: &str) -> Result<ParsedSchema> {
    let source: String = fs::read_to_string(path).with_context(|| {
        Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
            [path],
        )
        .about_file(path)
    })?;
    parse_seaorm_source(&source).with_context(|| {
        Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::CANNOT_PARSE,
            [path],
        )
        .about_file(path)
    })
}
