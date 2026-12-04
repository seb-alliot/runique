use crate::migration::data::Order;

/// Each of `couples` with the place `place` gives it, in their order.
pub(crate) fn placed<T>(couples: Vec<T>, place: impl Fn(&T) -> Order) -> Vec<(Order, T)> {
    couples
        .into_iter()
        .map(|couple| (place(&couple), couple))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_couple_keeps_its_order_beside_its_place() {
        let place = |couple: &&str| match *couple {
            "table" => Order::CreateTable,
            _ => Order::DeleteTable,
        };
        assert_eq!(
            placed(vec!["column", "table"], place),
            [
                (Order::DeleteTable, "column"),
                (Order::CreateTable, "table")
            ]
        );
        assert!(placed(Vec::new(), place).is_empty());
    }
}
