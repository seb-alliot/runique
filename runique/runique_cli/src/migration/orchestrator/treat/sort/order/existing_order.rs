/// The tables that stay and change, in the order their migrations run: by
/// name, after the tables renamed and the tables created.
pub(crate) fn existing_order(mut tables: Vec<String>) -> Vec<String> {
    tables.sort();
    tables
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_tables_go_by_name() {
        assert_eq!(
            existing_order(vec!["plats".into(), "menus".into()]),
            ["menus", "plats"]
        );
        assert!(existing_order(vec![]).is_empty());
    }
}
