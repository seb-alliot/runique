use super::RenameKey;
use crate::migration::data::key;

/// The line that refuses the renamed key when its new name is too long for
/// the database: it is checked like the name of a key that is created.
pub(crate) fn check(renamed: &RenameKey) -> Option<String> {
    key::create::check(&renamed.table, &renamed.key.key)
}
