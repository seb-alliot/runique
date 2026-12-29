use crate::migration::{
    data::Order,
    utils::{Couple, couples_where},
};

/// The couples of `couples` inside the table `table` that stays, each with
/// its place, in their order: its columns, keys and indexes, what the file
/// that changes it is written from. The answer of `rename` adds the table
/// renamed (`RenameAnswer::of_table`).
pub fn of_table<C: Couple + Clone>(couples: &[(Order, C)], table: &str) -> Vec<(Order, C)> {
    couples_where(couples, |couple| couple.in_table(table))
}
