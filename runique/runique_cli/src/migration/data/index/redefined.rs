use super::ParsedIndex;
use crate::migration::{
    data::column::{self, rename::RenameColumn},
    types::{ParsedColumn, ParsedSchema},
    utils::enum_name_of,
};

/// True when the model (`current`) has, under the name of `index`, an index
/// of its snapshot (`previous`), another index: other columns, once those
/// renamed among `columns` are followed, another uniqueness, another
/// condition or another search. A name the model gives (`as "..."`) says
/// nothing of either, and a column that takes the name of another leaves its
/// index behind.
///
/// An index with a condition or a search is written for the type of its
/// columns, and PostgreSQL refuses to change it under them: it is made again
/// around the change.
pub(super) fn redefined(
    index: &ParsedIndex,
    previous: &ParsedSchema,
    current: &ParsedSchema,
    columns: &[RenameColumn],
) -> bool {
    let now = |name: &str| column::rename::now(columns, name).to_string();
    let followed = index.with_columns(now);
    current
        .indexes
        .iter()
        .any(|other| other.name == index.name && *other != followed)
        || (!index.is_plain()
            && previous.columns.iter().any(|before| {
                index.names(&before.name)
                    && current
                        .columns
                        .iter()
                        .any(|after| after.name == now(&before.name) && retyped(before, after))
            }))
}

/// Whether the column holds another type: another kind, length or precision,
/// or another enum.
fn retyped(before: &ParsedColumn, after: &ParsedColumn) -> bool {
    let of_enum = |column: &ParsedColumn| {
        (!column.enum_string_values.is_empty()).then(|| enum_name_of(column))
    };
    before.col_type != after.col_type
        || before.max_length != after.max_length
        || before.decimal_len != after.decimal_len
        || of_enum(before) != of_enum(after)
}

#[cfg(test)]
mod tests {
    use runique_dsl::ast::{IndexMethod, IndexTest, IndexValue};

    use super::*;
    use crate::migration::types::{ColumnType, ParsedCondition};

    fn index(condition: &[(&str, IndexTest)], method: Option<IndexMethod>) -> ParsedIndex {
        ParsedIndex {
            name: "i".into(),
            columns: vec!["title".into()],
            condition: condition
                .iter()
                .map(|(column, test)| ParsedCondition {
                    column: column.to_string(),
                    test: test.clone(),
                })
                .collect(),
            method,
            ..ParsedIndex::default()
        }
    }

    fn schema(column: &str, col_type: ColumnType, index: &ParsedIndex) -> ParsedSchema {
        ParsedSchema {
            columns: vec![ParsedColumn {
                name: column.into(),
                col_type,
                ..ParsedColumn::default()
            }],
            indexes: vec![index.clone()],
            ..ParsedSchema::default()
        }
    }

    #[test]
    fn another_condition_or_search_under_the_same_name_is_another_index() {
        let not = |value: &str| IndexTest::Ne(IndexValue::Text(value.into()));
        let first = index(&[("kind", not("a"))], None);
        let before = schema("kind", ColumnType::String, &first);
        for (other, expected) in [
            (first.clone(), false),
            (index(&[("kind", not("b"))], None), true),
            (index(&[("kind", IndexTest::IsNull)], None), true),
            (index(&[], None), true),
            (
                index(&[("kind", not("a"))], Some(IndexMethod::Contains)),
                true,
            ),
        ] {
            let after = schema("kind", ColumnType::String, &other);
            assert_eq!(
                redefined(&first, &before, &after, &[]),
                expected,
                "{other:?}"
            );
        }
    }

    #[test]
    fn a_renamed_column_is_followed_in_the_condition() {
        let before = index(&[("kind", IndexTest::IsNull)], None);
        let after = index(&[("sort", IndexTest::IsNull)], None);
        let renamed = [RenameColumn {
            table: "books".into(),
            from: "kind".into(),
            to: "sort".into(),
        }];
        assert!(!redefined(
            &before,
            &schema("kind", ColumnType::String, &before),
            &schema("sort", ColumnType::String, &after),
            &renamed
        ));
    }

    #[test]
    fn only_an_index_with_a_condition_is_made_again_when_its_column_changes_type() {
        let partial = index(&[("kind", IndexTest::NotNull)], None);
        let plain = ParsedIndex {
            columns: vec!["kind".into()],
            ..index(&[], None)
        };
        for (index, expected) in [(partial, true), (plain, false)] {
            assert_eq!(
                redefined(
                    &index,
                    &schema("kind", ColumnType::String, &index),
                    &schema("kind", ColumnType::Text, &index),
                    &[]
                ),
                expected
            );
        }
    }
}
