//! `migration down` 3: the rows can take one value, and each has it, before
//! the database is touched; then what the database rolled back.
mod rolled_back;

pub(super) use rolled_back::rolled_back;

use anyhow::Result;

use crate::{
    migration::{
        data::column::create::takes_one_value,
        down::{
            collect_data::{Action, RowsToFill, Undone},
            treat::{Answer, not_unique},
        },
        utils::given_values::GivenValue,
    },
    utils::Refusal,
};

/// Refuses a column that no value typed once can fill: unique with several
/// rows to fill, or of a type that isn't typed.
pub(super) fn one_value_fits(undone: &[Undone], to_fill: &[RowsToFill]) -> Result<()> {
    for found in to_fill {
        let Action::ColumnToFill { table, column } = &undone[found.index].action else {
            continue;
        };
        let alone = found.rows == 1;
        let fits = takes_one_value(column) || (alone && takes_one_value(&not_unique(column)));
        if !fits {
            return Err(Refusal::new(
                runique_i18n::keys::cli::migrate::error::DOWN_NO_COMMON_VALUE,
                [table, &column.name],
            )
            .about_table(table)
            .into());
        }
    }
    Ok(())
}

/// The values given, each for the action that needs it; refused when one is
/// missing, naming every column and enum left without.
pub(super) fn all_given(undone: &[Undone], answers: Vec<Answer>) -> Result<Vec<GivenValue>> {
    let mut given = Vec::new();
    let mut missing = Vec::new();
    for (step, answer) in undone.iter().zip(answers) {
        match (&step.action, answer) {
            (_, Answer::NotNeeded) => {}
            (Action::ColumnToFill { table, column }, Answer::Given(value)) => {
                given.push(GivenValue::to_column(
                    &step.migration,
                    table,
                    &column.name,
                    (column.col_type, column.enum_name.as_deref()),
                    &value,
                ));
            }
            (Action::EnumValueToRemove { name, value, .. }, Answer::Given(taken)) => {
                given.push(GivenValue::to_enum_rows(
                    &step.migration,
                    name,
                    value,
                    &taken,
                ));
            }
            (Action::ColumnToFill { table, column }, Answer::Missing) => {
                missing.push(format!("  {table}.{}", column.name));
            }
            (Action::EnumValueToRemove { name, value, .. }, Answer::Missing) => {
                missing.push(format!("  enum {name}: {value}"));
            }
            (_, Answer::Given(_) | Answer::Missing) => {}
        }
    }
    if missing.is_empty() {
        return Ok(given);
    }
    Err(Refusal::new(
        runique_i18n::keys::cli::migrate::error::DOWN_VALUES_MISSING,
        [missing.join("\n")],
    )
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::column::sample_column,
        types::{ColumnType, ParsedColumn},
    };

    fn to_fill(column: ParsedColumn) -> Undone {
        Undone {
            migration: "m1".into(),
            action: Action::ColumnToFill {
                table: "books".into(),
                column,
            },
        }
    }

    fn to_remove() -> Undone {
        Undone {
            migration: "m2".into(),
            action: Action::EnumValueToRemove {
                name: "genre".into(),
                value: "Conte".into(),
                former_values: vec!["Roman".into()],
                places: Vec::new(),
            },
        }
    }

    #[test]
    fn a_unique_column_is_filled_for_one_row_only() {
        let unique = || ParsedColumn {
            unique: true,
            ..sample_column("slug")
        };
        let bytes = || ParsedColumn {
            col_type: ColumnType::Blob,
            ..sample_column("cover")
        };
        for (column, rows, fits) in [
            (sample_column("title"), 2, true),
            (unique(), 1, true),
            (unique(), 2, false),
            (bytes(), 1, false),
        ] {
            let name = column.name.clone();
            let found = RowsToFill {
                index: 0,
                rows,
                place: None,
            };
            let checked = one_value_fits(&[to_fill(column)], &[found]);
            assert_eq!(checked.is_ok(), fits, "{name}, {rows}");
            if let Err(refused) = checked {
                let refusal = refused.downcast_ref::<Refusal>().unwrap();
                assert_eq!(
                    refusal.key,
                    runique_i18n::keys::cli::migrate::error::DOWN_NO_COMMON_VALUE
                );
                assert_eq!(refusal.args, ["books", name.as_str()]);
            }
        }
    }

    #[test]
    fn each_value_goes_to_the_migration_that_asks_for_it() {
        let undone = [to_fill(sample_column("title")), to_remove()];
        let given = all_given(
            &undone,
            vec![Answer::Given("a".into()), Answer::Given("Roman".into())],
        )
        .unwrap();
        assert_eq!(
            given,
            [
                GivenValue::to_column("m1", "books", "title", (ColumnType::String, None), "a"),
                GivenValue::to_enum_rows("m2", "genre", "Conte", "Roman"),
            ]
        );
        assert!(
            all_given(&undone, vec![Answer::NotNeeded, Answer::NotNeeded])
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn every_missing_value_is_named() {
        let undone = [to_fill(sample_column("title")), to_remove()];
        let refused = all_given(&undone, vec![Answer::Missing, Answer::Missing]).unwrap_err();
        let refusal = refused.downcast_ref::<Refusal>().unwrap();
        assert_eq!(
            refusal.key,
            runique_i18n::keys::cli::migrate::error::DOWN_VALUES_MISSING
        );
        assert_eq!(refusal.args, ["  books.title\n  enum genre: Conte"]);
    }
}
