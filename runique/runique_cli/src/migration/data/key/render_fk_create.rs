use super::{fk_constraint_name, statement};
use crate::migration::types::ParsedFk;

/// `ForeignKey::create()…` for the key `fk` of `table`, under the name its
/// tables give it, each line indented by `indent`.
pub(crate) fn render_fk_create(table: &str, fk: &ParsedFk, indent: &str) -> String {
    let name = fk_constraint_name(table, &fk.from_column, &fk.to_table);
    statement(&name, table, fk, &fk.to_table, indent)
}
