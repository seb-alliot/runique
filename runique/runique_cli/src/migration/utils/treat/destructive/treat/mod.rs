//! Destructive elements 2: what a run would lose, or may lose, found case
//! by case. Each case is a function in its file; `destructive` puts them
//! together.
mod cascade_key;
mod column;
mod column_decimal;
mod column_length;
mod column_required;
mod column_type;
mod decimal_may_shrink;
mod destructive;
mod dropped_as_changes;
mod key;
mod length_may_shrink;
mod table;

use crate::migration::types::Changes;

use cascade_key::cascade_key;
use column::column;
use column_decimal::column_decimal;
use column_length::column_length;
use column_required::column_required;
use column_type::column_type;
pub use decimal_may_shrink::decimal_may_shrink;
pub(crate) use destructive::found;
pub use destructive::{
    Destructive, DestructiveItem, collect_destructive_messages, destructive, dropped_table_messages,
};
pub use dropped_as_changes::dropped_as_changes;
use key::key;
pub use length_may_shrink::length_may_shrink;
use table::table;
