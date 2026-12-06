use crate::migration::builder_data::{create::CreateAnswer, delete::DeleteAnswer, read::ReadState};

/// The next table whose file depends on a table set aside in this run
/// (`paused`), with the table it depends on: it follows into the pause.
///
/// - a table dropped that a paused table still references, by the snapshot
///   that table keeps: its drop would fail;
/// - a table created, or given a key, toward the new name of a paused
///   rename: that name doesn't exist, the table keeps its former one.
pub(crate) fn follows_pause(
    paused: &[String],
    state: &ReadState,
    create: &CreateAnswer,
    delete: &DeleteAnswer,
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
        let renamed_away = snapshot.is_none() && state.renames.iter().any(|c| c.to == *on);
        if !renamed_away {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        Create, CreateKey, CreateTable, Delete, DeleteTable, ParsedSchema,
        builder_data::read::treat::NameChange,
        tests::{created_of, deleted_of},
        types::ParsedFk,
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
                &dropping(&["categories"])
            ),
            Some(("categories".to_string(), "menus".to_string()))
        );
        assert_eq!(
            follows_pause(&paused("menus"), &state, &none, &dropping(&["other"])),
            None,
            "a key to a table that is not dropped"
        );
        assert_eq!(
            follows_pause(&paused("menus"), &state, &none, &DeleteAnswer::default()),
            None
        );

        let own = ReadState {
            snapshots: vec![schema("menus", &["menus"])],
            ..ReadState::default()
        };
        assert_eq!(
            follows_pause(&paused("menus"), &own, &none, &dropping(&["menus"])),
            None,
            "a table never follows itself"
        );
        assert_eq!(
            follows_pause(&[], &state, &none, &dropping(&["categories"])),
            None,
            "nothing paused, nothing followed"
        );
    }

    // A table created with a key to the new name of a paused rename follows
    // it; the rename must be one: a table with a snapshot, or a name no
    // rename leads to, is not.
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
            follows_pause(&paused("bakery"), &renamed, &review, &nothing),
            Some(("review".to_string(), "bakery".to_string()))
        );
        // No rename leads to the name, no snapshot has it: not a rename.
        assert_eq!(
            follows_pause(&paused("bakery"), &ReadState::default(), &review, &nothing),
            None
        );
        // A rename leads to the name, but the table has a snapshot under it:
        // it is not the rename that is paused.
        let known = ReadState {
            snapshots: vec![schema("bakery", &[])],
            ..renamed.clone()
        };
        assert_eq!(
            follows_pause(&paused("bakery"), &known, &review, &nothing),
            None
        );
        // A created table whose keys go elsewhere does not follow.
        let elsewhere = creating(vec![schema("review", &["shop"])]);
        assert_eq!(
            follows_pause(&paused("bakery"), &renamed, &elsewhere, &nothing),
            None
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
            follows_pause(&paused("bakery"), &renamed, &key("bakery"), &nothing),
            Some(("product".to_string(), "bakery".to_string()))
        );
        assert_eq!(
            follows_pause(&paused("bakery"), &renamed, &key("shop"), &nothing),
            None
        );
    }
}
