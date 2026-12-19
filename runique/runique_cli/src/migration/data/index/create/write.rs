use super::statement::statement;
use crate::migration::types::ParsedIndex;

pub(crate) fn write(table: &str, index: &ParsedIndex) -> String {
    format!(
        "{}\n",
        statement(table, &index.name, &index.columns, index.unique)
    )
}
