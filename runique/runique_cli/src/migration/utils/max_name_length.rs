/// The longest name a key or an index may have: MySQL refuses an identifier
/// over 64 characters, and PostgreSQL keeps 63 (`NAMEDATALEN - 1`), one
/// less. The same bound on every engine.
pub(crate) const MAX_NAME_LENGTH: usize = 63;
