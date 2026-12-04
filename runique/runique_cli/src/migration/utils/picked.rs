/// What `pick` takes among `couples`, in their order: the couples of one
/// type, out of the enum of a variant.
pub(crate) fn picked<'a, C: 'a, T: Clone + 'a>(
    couples: impl Iterator<Item = &'a C>,
    pick: impl Fn(&'a C) -> Option<&'a T>,
) -> Vec<T> {
    couples.filter_map(pick).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_picked_comes_back_in_its_order() {
        let couples = [Ok(1), Err("a"), Ok(2)];
        let numbers: Vec<i32> = picked(couples.iter(), |couple| couple.as_ref().ok());
        assert_eq!(numbers, [1, 2]);
        let none: Vec<i32> = picked(std::iter::empty::<&Result<i32, &str>>(), |c| {
            c.as_ref().ok()
        });
        assert!(none.is_empty());
    }
}
