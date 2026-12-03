//! Destructive elements 2: what a run would lose, or may lose, found by a
//! `match` on each couple; one type, `DestructiveItem`.
mod decimal_may_shrink;
mod destructive;
mod destructive_items;
mod follows_pause;
mod length_may_shrink;
mod of_update;

pub use decimal_may_shrink::decimal_may_shrink;
pub use destructive::DestructiveItem;
pub use destructive_items::destructive_items;
pub(crate) use follows_pause::follows_pause;
pub use length_may_shrink::length_may_shrink;
