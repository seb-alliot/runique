use crate::master::{Connection, FromMaster, Paths};

/// `migration down` 1.1: takes from the master the connection and the
/// folders; the number of migrations to roll back comes beside.
pub(in crate::migration::down) fn from_master(from_master: FromMaster) -> (Connection, Paths) {
    (from_master.connection, from_master.paths)
}
