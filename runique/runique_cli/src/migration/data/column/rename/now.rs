use super::RenameColumn;

/// The name `column` has once the columns of its table are `renamed`.
pub(crate) fn now<'a>(renamed: &'a [RenameColumn], column: &'a str) -> &'a str {
    renamed
        .iter()
        .find(|rename| rename.from == column)
        .map_or(column, |rename| &rename.to)
}
