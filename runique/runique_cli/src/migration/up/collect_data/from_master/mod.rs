use runique_dsl::ast::PkType;

use crate::master::{Connection, FromMaster, Paths};

/// `migration up` 1.1: takes from the master the type of the primary key,
/// the connection and the folders.
pub(in crate::migration::up) fn from_master(
    from_master: FromMaster,
) -> (PkType, Connection, Paths) {
    let FromMaster {
        primary_key,
        connection,
        paths,
        ..
    } = from_master;
    (primary_key, connection, paths)
}
