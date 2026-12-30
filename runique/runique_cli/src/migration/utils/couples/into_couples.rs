/// What a find found, as the couples of a variant, in the same order.
pub(crate) fn into_couples<T, C: From<T>>(found: impl IntoIterator<Item = T>) -> Vec<C> {
    found.into_iter().map(C::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_found_makes_its_couple_in_the_same_order() {
        let couples: Vec<i64> = into_couples(vec![2_i32, 1]);
        assert_eq!(couples, [2, 1]);
        assert!(into_couples::<i32, i64>(Vec::new()).is_empty());
    }
}
