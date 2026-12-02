//! Each type a migration acts on, with everything about it: one folder per
//! type, one per action inside. The rest of the code only calls them.
//!
//! At the root, what the writings of several types share: a statement run
//! by the manager, a change to an existing table, the test that leaves
//! SQLite out, a call to the `runtime`; and when each action runs
//! (`Order`).
pub(crate) mod column;
pub(crate) mod enum_column;
pub(crate) mod enum_type;
pub(crate) mod enum_value;
pub(crate) mod index;
pub(crate) mod key;
pub(crate) mod primary_key;
pub(crate) mod table;

mod alter_table;
mod by_manager;
mod order;
mod runtime_call;
mod unless_sqlite;

pub(crate) use alter_table::alter_table;
pub(crate) use by_manager::by_manager;
pub use order::Order;
pub(crate) use runtime_call::{RUNTIME, runtime_call, runtime_call_lines, text, texts};
#[cfg(test)]
pub(crate) use unless_sqlite::NOT_SQLITE;
pub(crate) use unless_sqlite::unless_sqlite;
