use runique_dsl::ast::PkType;

use crate::master::{Connection, FromMaster, Paths};

/// `migration down` 1.1: takes from the master the type of `Pk`, the
/// connection and the folders; the number of migrations to roll back comes
/// beside.
pub(in crate::migration::down) fn from_master(
    from_master: FromMaster,
) -> (PkType, Connection, Paths) {
    (
        from_master.primary_key,
        from_master.connection,
        from_master.paths,
    )
}
