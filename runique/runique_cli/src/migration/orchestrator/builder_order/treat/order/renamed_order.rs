use crate::migration::{data::table::rename::RenameTable, utils::rename_steps};

/// The name a table waits under while another one takes its name.
const PROVISIONAL_TABLE: &str = "provisional";

/// The renames of the tables in the order their migrations run
/// (`rename_steps`), before every other table of the run. Tables that swap
/// their names have one more: one of them waits under a provisional name,
/// which no table of `taken` has.
pub(crate) fn renamed_order(renamed: &[RenameTable], taken: &[&str]) -> Vec<RenameTable> {
    let renames: Vec<(String, String)> = renamed
        .iter()
        .map(|rename| (rename.from.clone(), rename.to.clone()))
        .collect();
    let mut free = (1..)
        .map(|number| match number {
            1 => PROVISIONAL_TABLE.to_string(),
            _ => format!("{PROVISIONAL_TABLE}_{number}"),
        })
        .filter(|name| !taken.contains(&name.as_str()));
    rename_steps(&renames, || free.next().expect("the numbers have no end"))
        .into_iter()
        .map(|(from, to)| RenameTable { from, to })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rename(from: &str, to: &str) -> RenameTable {
        RenameTable {
            from: from.into(),
            to: to.into(),
        }
    }

    #[test]
    fn the_renamed_tables_run_by_the_name_they_take() {
        assert_eq!(
            renamed_order(&[rename("a_old", "z"), rename("z_old", "r")], &[]),
            [rename("z_old", "r"), rename("a_old", "z")]
        );
        assert!(renamed_order(&[], &[]).is_empty());
    }

    #[test]
    fn the_provisional_name_is_one_no_table_has() {
        let swapped = [rename("a", "b"), rename("b", "a")];
        assert_eq!(
            renamed_order(&swapped, &["a", "b", "provisional"]),
            [
                rename("b", "provisional_2"),
                rename("a", "b"),
                rename("provisional_2", "a"),
            ]
        );
    }
}
