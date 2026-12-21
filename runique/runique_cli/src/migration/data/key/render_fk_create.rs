use super::statement;
use crate::migration::types::ParsedFk;

/// `ForeignKey::create()…` for the key `fk` of `table`, under the name its
/// tables give it, each line indented by `indent`.
pub(crate) fn render_fk_create(table: &str, fk: &ParsedFk, indent: &str) -> String {
    let name = fk.name_in(table);
    statement(&name, table, fk, &fk.to_table, indent)
}
