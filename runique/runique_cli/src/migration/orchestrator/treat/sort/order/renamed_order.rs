use crate::migration::data::table::rename::RenameTable;

/// The renamed tables in the order their migrations run, by the name they
/// take: before every other table of the run, which names them as they are
/// called now.
pub(crate) fn renamed_order(mut renamed: Vec<RenameTable>) -> Vec<RenameTable> {
    renamed.sort_by(|a, b| a.to.cmp(&b.to));
    renamed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renamed_tables_go_by_the_name_they_take() {
        let rename = |from: &str, to: &str| RenameTable {
            from: from.into(),
            to: to.into(),
        };
        assert_eq!(
            renamed_order(vec![rename("a_old", "z"), rename("z_old", "r")]),
            [rename("z_old", "r"), rename("a_old", "z")]
        );
        assert!(renamed_order(vec![]).is_empty());
    }
}
