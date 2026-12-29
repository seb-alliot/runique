use crate::migration::data::Order;

/// The couples of `couples` that `keep`, each with its place, in their
/// order: an answer narrowed to what one file is written from.
pub(crate) fn couples_where<T: Clone>(
    couples: &[(Order, T)],
    keep: impl Fn(&T) -> bool,
) -> Vec<(Order, T)> {
    couples
        .iter()
        .filter(|(_, couple)| keep(couple))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_couples_kept_keep_their_place_and_order() {
        let couples = [
            (Order::CreateTable, "a"),
            (Order::DeleteTable, "b"),
            (Order::CreateTable, "c"),
        ];
        assert_eq!(
            couples_where(&couples, |couple| *couple != "b"),
            [(Order::CreateTable, "a"), (Order::CreateTable, "c")]
        );
        assert!(couples_where(&couples, |_| false).is_empty());
    }
}
