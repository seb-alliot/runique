//! The order tables are dropped in.
use super::creation_order;
use crate::migration::data::table::delete::DeleteTable;

/// The order tables are dropped in: the reverse of the order they would be
/// created in, so a table always goes before the ones it references. Both
/// PostgreSQL and MySQL refuse to drop a table a foreign key still points
/// to, even when both tables are empty.
///
/// Returns `deleted` in its creation order (as `creation_order` gives it),
/// reversed. In a cycle of keys no order works: the keys left pointing
/// to a table not dropped yet are found by `cycle_keys` on the creation
/// order, and removed before that table.
pub fn drop_order(deleted: Vec<DeleteTable>) -> Vec<DeleteTable> {
    let mut order = creation_order(deleted, |deleted| &deleted.table);
    order.reverse();
    order
}
