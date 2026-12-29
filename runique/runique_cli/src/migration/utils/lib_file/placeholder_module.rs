//! The module `sea-orm-cli` writes in a new migration crate.

/// Literal placeholder module name `sea-orm-cli migrate init` always generates
/// (a fixed string, not templated with a timestamp; confirmed by direct testing).
pub(crate) const SEA_ORM_CLI_PLACEHOLDER_MODULE: &str = "m20220101_000001_create_table";
