use crate::migration::{
    builder_data::{
        create::CreateAnswer, delete::DeleteAnswer, read::ReadState, rename::RenameAnswer,
    },
    data::table::delete::FRAMEWORK_TABLE_PREFIX,
    utils::enum_name_of,
};

/// The next table whose file depends on a table set aside in this run
/// (`paused`), with the table it depends on: it follows into the pause.
///
/// - a table dropped that a paused table still references, by the snapshot
///   that table keeps: its drop would fail;
/// - a table created, or given a key, toward a name the database doesn't
///   have, or has for another table: the new name of a paused rename, or a
///   paused table still to be created;
/// - a table that uses an enum the paused one uses too, when a value of it
///   is merged into another: the enum is shared, it is merged for every
///   table or for none.
pub(crate) fn follows_pause(
    paused: &[String],
    state: &ReadState,
    create: &CreateAnswer,
    delete: &DeleteAnswer,
    rename: &RenameAnswer,
) -> Option<(String, String)> {
    let dropped = delete.tables();
    for on in paused {
        let snapshot = state.snapshots.iter().find(|s| s.table_name == *on);
        if let Some(snapshot) = snapshot
            && let Some(key) = snapshot.foreign_keys.iter().find(|key| {
                key.to_table != *on
                    && dropped
                        .iter()
                        .any(|deleted| deleted.table.table_name == key.to_table)
            })
        {
            return Some((key.to_table.clone(), on.clone()));
        }
        if let Some(table) = shares_a_merge(on, state, delete, rename) {
            return Some((table, on.clone()));
        }
        // A paused rename leaves the name to the table it was to take it from.
        let renamed_to_it = state.renames.iter().any(|change| {
            change.to == *on
                && state
                    .snapshots
                    .iter()
                    .any(|known| known.table_name == change.from)
        });
        let not_there = snapshot.is_none() && !on.starts_with(FRAMEWORK_TABLE_PREFIX);
        if !(not_there || renamed_to_it) {
            continue;
        }
        let created = create.tables().into_iter().find(|created| {
            created
                .table
                .foreign_keys
                .iter()
                .any(|key| key.to_table == *on)
        });
        if let Some(created) = created {
            return Some((created.table.table_name, on.clone()));
        }
        if let Some(key) = create
            .keys()
            .into_iter()
            .find(|key| key.key.to_table == *on)
        {
            return Some((key.table, on.clone()));
        }
    }
    None
}

/// A table that stays in the run and uses an enum with a value merged, when
/// `on` uses this enum too: in the database, by its snapshot, under the name
/// the enum has there.
fn shares_a_merge(
    on: &str,
    state: &ReadState,
    delete: &DeleteAnswer,
    rename: &RenameAnswer,
) -> Option<String> {
    let used: Vec<String> = state
        .snapshots
        .iter()
        .chain(&state.extension_snapshots)
        .filter(|snapshot| snapshot.table_name == on)
        .flat_map(|snapshot| &snapshot.columns)
        .filter(|column| !column.enum_string_values.is_empty())
        .map(enum_name_of)
        .collect();
    let types = rename.enum_types();
    delete.merged_values().into_iter().find_map(|merged| {
        let there = types
            .iter()
            .find(|renamed| renamed.to == merged.enum_name)
            .map_or(&merged.enum_name, |renamed| &renamed.from);
        if !used.contains(there) {
            return None;
        }
        merged.places.first().map(|place| place.table.clone())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        Create, CreateKey, CreateTable, Delete, DeleteEnumValue, DeleteTable, ParsedSchema, Rename,
        RenameEnumType,
        builder_data::read::treat::NameChange,
        tests::{created_of, deleted_of, renamed_of},
        types::{EnumPlace, ParsedColumn, ParsedFk},
    };

    fn schema(name: &str, keys_to: &[&str]) -> ParsedSchema {
        ParsedSchema {
            table_name: name.to_string(),
            foreign_keys: keys_to
                .iter()
                .map(|to| ParsedFk {
                    from_column: format!("{to}_id"),
                    to_table: (*to).to_string(),
                    ..crate::migration::data::key::sample_key()
                })
                .collect(),
            ..ParsedSchema::default()
        }
    }

    fn dropping(tables: &[&str]) -> DeleteAnswer {
        deleted_of(
            tables
                .iter()
                .map(|name| {
                    Delete::Table(DeleteTable {
                        table: schema(name, &[]),
                    })
                })
                .collect(),
        )
    }

    fn creating(tables: Vec<ParsedSchema>) -> CreateAnswer {
        created_of(
            tables
                .into_iter()
                .map(|table| Create::Table(CreateTable { table }))
                .collect(),
        )
    }

    fn paused(on: &str) -> Vec<String> {
        vec![on.to_string()]
    }

    // A table dropped that a paused table still has a key to follows it; a
    // key to a table that stays, or the key of the table to itself, does not.
    #[test]
    fn a_dropped_table_follows_a_paused_table_that_has_a_key_to_it_and_only_then() {
        let state = ReadState {
            snapshots: vec![schema("menus", &["categories", "menus"])],
            ..ReadState::default()
        };
        let none = CreateAnswer::default();

        assert_eq!(
            follows_pause(
                &paused("menus"),
                &state,
                &none,
                &dropping(&["categories"]),
                &RenameAnswer::default()
            ),
            Some(("categories".to_string(), "menus".to_string()))
        );
        assert_eq!(
            follows_pause(
                &paused("menus"),
                &state,
                &none,
                &dropping(&["other"]),
                &RenameAnswer::default()
            ),
            None,
            "a key to a table that is not dropped"
        );
        assert_eq!(
            follows_pause(
                &paused("menus"),
                &state,
                &none,
                &DeleteAnswer::default(),
                &RenameAnswer::default()
            ),
            None
        );

        let own = ReadState {
            snapshots: vec![schema("menus", &["menus"])],
            ..ReadState::default()
        };
        assert_eq!(
            follows_pause(
                &paused("menus"),
                &own,
                &none,
                &dropping(&["menus"]),
                &RenameAnswer::default()
            ),
            None,
            "a table never follows itself"
        );
        assert_eq!(
            follows_pause(
                &[],
                &state,
                &none,
                &dropping(&["categories"]),
                &RenameAnswer::default()
            ),
            None,
            "nothing paused, nothing followed"
        );
    }

    // A table created with a key to a name the database doesn't have, the new
    // name of a paused rename for one, follows it; a key to a table that has
    // a snapshot doesn't.
    #[test]
    fn a_table_keyed_to_the_new_name_of_a_paused_rename_follows_it_only_then() {
        let renamed = ReadState {
            renames: vec![NameChange {
                from: "shop".into(),
                to: "bakery".into(),
            }],
            ..ReadState::default()
        };
        let review = creating(vec![schema("review", &["bakery"])]);
        let nothing = DeleteAnswer::default();

        assert_eq!(
            follows_pause(
                &paused("bakery"),
                &renamed,
                &review,
                &nothing,
                &RenameAnswer::default()
            ),
            Some(("review".to_string(), "bakery".to_string()))
        );
        // No rename leads to the name: a table still to be created, set aside
        // as well. A table of the framework is always there.
        assert_eq!(
            follows_pause(
                &paused("bakery"),
                &ReadState::default(),
                &review,
                &nothing,
                &RenameAnswer::default()
            ),
            Some(("review".to_string(), "bakery".to_string()))
        );
        let of_user = creating(vec![schema("review", &["eihwaz_users"])]);
        assert_eq!(
            follows_pause(
                &paused("eihwaz_users"),
                &ReadState::default(),
                &of_user,
                &nothing,
                &RenameAnswer::default()
            ),
            None
        );
        // A rename leads to the name, but the table has a snapshot under it:
        // it is not the rename that is paused.
        let known = ReadState {
            snapshots: vec![schema("bakery", &[])],
            ..renamed.clone()
        };
        assert_eq!(
            follows_pause(
                &paused("bakery"),
                &known,
                &review,
                &nothing,
                &RenameAnswer::default()
            ),
            None
        );
        // A created table whose keys go elsewhere does not follow.
        let elsewhere = creating(vec![schema("review", &["shop"])]);
        assert_eq!(
            follows_pause(
                &paused("bakery"),
                &renamed,
                &elsewhere,
                &nothing,
                &RenameAnswer::default()
            ),
            None
        );
    }

    // Two tables exchange their names and the exchange is paused: both names
    // have a snapshot, each the one of the other table.
    #[test]
    fn a_table_keyed_to_a_name_two_paused_tables_exchange_follows() {
        let change = |from: &str, to: &str| NameChange {
            from: from.into(),
            to: to.into(),
        };
        let swapped = ReadState {
            snapshots: vec![schema("shop", &[]), schema("bakery", &[])],
            renames: vec![change("shop", "bakery"), change("bakery", "shop")],
            ..ReadState::default()
        };
        let review = creating(vec![schema("review", &["bakery"])]);
        assert_eq!(
            follows_pause(
                &paused("bakery"),
                &swapped,
                &review,
                &DeleteAnswer::default(),
                &RenameAnswer::default()
            ),
            Some(("review".to_string(), "bakery".to_string()))
        );
    }

    // A key added to an existing table, toward the new name of a paused
    // rename, follows it too.
    #[test]
    fn a_table_given_a_key_to_the_new_name_of_a_paused_rename_follows_it() {
        let renamed = ReadState {
            renames: vec![NameChange {
                from: "shop".into(),
                to: "bakery".into(),
            }],
            ..ReadState::default()
        };
        let key = |to: &str| {
            created_of(vec![Create::Key(CreateKey {
                table: "product".into(),
                key: ParsedFk {
                    from_column: "shop_id".into(),
                    to_table: to.into(),
                    ..crate::migration::data::key::sample_key()
                },
            })])
        };
        let nothing = DeleteAnswer::default();

        assert_eq!(
            follows_pause(
                &paused("bakery"),
                &renamed,
                &key("bakery"),
                &nothing,
                &RenameAnswer::default()
            ),
            Some(("product".to_string(), "bakery".to_string()))
        );
        assert_eq!(
            follows_pause(
                &paused("bakery"),
                &renamed,
                &key("shop"),
                &nothing,
                &RenameAnswer::default()
            ),
            None
        );
    }

    fn using(table: &str, enum_name: &str) -> ParsedSchema {
        ParsedSchema {
            columns: vec![ParsedColumn {
                name: "genre".into(),
                enum_name: Some(enum_name.into()),
                enum_string_values: vec!["Roman".into(), "Poesie".into()],
                ..ParsedColumn::default()
            }],
            ..schema(table, &[])
        }
    }

    fn removing(change_to: Option<&str>, used_by: &[&str]) -> DeleteAnswer {
        deleted_of(vec![Delete::EnumValue(DeleteEnumValue {
            enum_name: "genre".into(),
            value: "Poesie".into(),
            change_to: change_to.map(str::to_string),
            places: used_by
                .iter()
                .map(|table| EnumPlace {
                    table: (*table).to_string(),
                    column: "genre".into(),
                })
                .collect(),
        })])
    }

    // An enum is merged for every table or for none: those that use it
    // follow the one set aside, and a table of another enum doesn't.
    #[test]
    fn the_tables_of_a_merged_enum_follow_the_paused_one_that_uses_it() {
        let state = ReadState {
            snapshots: vec![using("books", "Genre"), using("moods", "Mood")],
            extension_snapshots: vec![using("eihwaz_users", "Genre")],
            ..ReadState::default()
        };
        let follows = |on: &str, delete: &DeleteAnswer| {
            follows_pause(
                &paused(on),
                &state,
                &CreateAnswer::default(),
                delete,
                &RenameAnswer::default(),
            )
        };
        let merged = removing(Some("Roman"), &["movies", "songs"]);
        for on in ["books", "eihwaz_users"] {
            assert_eq!(
                follows(on, &merged),
                Some(("movies".to_string(), on.to_string()))
            );
        }
        assert_eq!(follows("moods", &merged), None);
        assert_eq!(follows("books", &removing(Some("Roman"), &[])), None);
        assert_eq!(follows("books", &removing(None, &["movies"])), None);
    }

    // The enum takes another name in the same run: the paused table knows it
    // by the former one.
    #[test]
    fn a_merged_enum_that_is_renamed_is_found_by_its_former_name() {
        let state = ReadState {
            snapshots: vec![using("books", "Style")],
            ..ReadState::default()
        };
        let renamed = renamed_of(vec![Rename::EnumType(RenameEnumType {
            from: "style".into(),
            to: "genre".into(),
        })]);
        let follows = |rename: &RenameAnswer| {
            follows_pause(
                &paused("books"),
                &state,
                &CreateAnswer::default(),
                &removing(Some("Roman"), &["movies"]),
                rename,
            )
        };
        assert_eq!(
            follows(&renamed),
            Some(("movies".to_string(), "books".to_string()))
        );
        assert_eq!(follows(&RenameAnswer::default()), None);
    }
}
