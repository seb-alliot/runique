use super::{create::CreateKey, delete::DeleteKey, key_followed, key_identity};
use crate::migration::data::{column::rename::RenameColumn, table::rename::RenameTable};

/// Whether `created` is the key `deleted`, added again because one of its
/// columns is renamed: once the `tables` and the `columns` of the run are
/// renamed, both say the same thing. No row is lost, none can be deleted that
/// could not be before.
pub(crate) fn added_again(
    deleted: &DeleteKey,
    created: &CreateKey,
    tables: &[RenameTable],
    columns: &[RenameColumn],
) -> bool {
    let followed = key_followed(&deleted.key, &deleted.table, tables, columns);
    deleted.table == created.table && key_identity(&followed) == key_identity(&created.key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        data::key::sample_key,
        types::{FkAction, ParsedFk},
    };

    fn renamed(from: &str, to: &str) -> RenameColumn {
        RenameColumn {
            table: "books".into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn deleted(key: ParsedFk) -> DeleteKey {
        DeleteKey {
            table: "books".into(),
            named_for: "books".into(),
            target_at_run: key.to_table.clone(),
            key,
        }
    }

    fn created(table: &str, key: ParsedFk) -> CreateKey {
        CreateKey {
            table: table.into(),
            key,
        }
    }

    #[test]
    fn a_key_whose_column_is_renamed_is_the_same_key() {
        let columns = [renamed("author_id", "writer_id")];
        let on_writer = ParsedFk {
            from_column: "writer_id".into(),
            ..sample_key()
        };
        let same = |table: &str, key: ParsedFk, columns: &[RenameColumn]| {
            added_again(&deleted(sample_key()), &created(table, key), &[], columns)
        };
        assert!(same("books", on_writer.clone(), &columns));
        // Without the rename, in another table, with another action or to
        // another target, it is another key.
        assert!(!same("books", on_writer.clone(), &[]));
        assert!(!same("notes", on_writer.clone(), &columns));
        assert!(!same(
            "books",
            ParsedFk {
                on_delete: FkAction::SetNull,
                ..on_writer.clone()
            },
            &columns
        ));
        assert!(!same(
            "books",
            ParsedFk {
                to_table: "editors".into(),
                ..on_writer
            },
            &columns
        ));
    }

    #[test]
    fn the_target_renamed_in_the_same_run_is_followed() {
        let tables = [RenameTable {
            from: "authors".into(),
            to: "writers".into(),
        }];
        let columns = [renamed("author_id", "writer_id")];
        let now = ParsedFk {
            from_column: "writer_id".into(),
            to_table: "writers".into(),
            ..sample_key()
        };
        let created = created("books", now);
        assert!(added_again(
            &deleted(sample_key()),
            &created,
            &tables,
            &columns
        ));
        assert!(!added_again(
            &deleted(sample_key()),
            &created,
            &[],
            &columns
        ));
    }

    #[test]
    fn two_columns_that_swap_their_names_keep_each_its_key() {
        let columns = [
            renamed("author_id", "editor_id"),
            renamed("editor_id", "author_id"),
        ];
        let on_editor = ParsedFk {
            from_column: "editor_id".into(),
            ..sample_key()
        };
        let author = deleted(sample_key());
        assert!(added_again(
            &author,
            &created("books", on_editor),
            &[],
            &columns
        ));
        assert!(!added_again(
            &author,
            &created("books", sample_key()),
            &[],
            &columns
        ));
    }

    #[test]
    fn each_column_of_a_key_of_several_is_followed() {
        let key = |second: &str| ParsedFk {
            more_columns: vec![(second.into(), "country".into())],
            ..sample_key()
        };
        let columns = [renamed("land", "country")];
        let now = created("books", key("country"));
        assert!(added_again(&deleted(key("land")), &now, &[], &columns));
        assert!(!added_again(&deleted(key("land")), &now, &[], &[]));
    }
}
