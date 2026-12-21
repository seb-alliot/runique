/// Builds the FK constraint name. Length (MySQL hard-reject over 64 characters) is
/// validated upfront, before any file generation runs (see `key::create::check`), so
/// this stays a pure formatter.
/// `from`: the columns of the key, joined by `_`.
/// Only `ParsedFk::name_in` calls it: the create and drop statements for the same FK must
/// always agree on the exact name, the one the model gives included.
pub(super) fn fk_constraint_name(table: &str, from: &str, to_table: &str) -> String {
    format!("{table}_{from}_{to_table}_fkey")
}
