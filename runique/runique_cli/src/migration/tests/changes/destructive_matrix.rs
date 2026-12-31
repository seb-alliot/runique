use runique_i18n::tf;

use crate::migration::tests::*;

// ── Destructive guard matrix ──

fn redefined(from: ParsedColumn, to: ParsedColumn) -> Diff {
    answered(
        vec![],
        vec![Update::Column(UpdateColumn {
            table: "t".into(),
            name: to.name.clone(),
            from,
            to,
        })],
        vec![],
    )
}

#[test]
fn destructive_type_change_is_flagged() {
    let old = ParsedColumn {
        name: "age".into(),
        col_type: crate::migration::ColumnType::Integer,
        ..Default::default()
    };
    let new = ParsedColumn {
        name: "age".into(),
        col_type: crate::migration::ColumnType::String,
        ..Default::default()
    };
    let msgs = destructive_lines(&redefined(old, new));
    assert!(
        msgs.iter().any(|m| m.contains("type Integer -> String")),
        "{msgs:?}"
    );
}

#[test]
fn destructive_nullable_to_not_null_is_flagged() {
    let old = ParsedColumn {
        name: "bio".into(),
        col_type: crate::migration::ColumnType::String,
        nullable: true,
        ..Default::default()
    };
    let new = ParsedColumn {
        name: "bio".into(),
        col_type: crate::migration::ColumnType::String,
        nullable: false,
        ..Default::default()
    };
    let msgs = destructive_lines(&redefined(old, new));
    assert!(
        msgs.iter().any(|m| m.contains("nullable -> not_null")),
        "{msgs:?}"
    );
}

#[test]
fn destructive_drop_fk_is_flagged() {
    let diff = answered(
        vec![],
        vec![],
        vec![Delete::Key(DeleteKey {
            table: "t".into(),
            key: ParsedFk {
                from_column: "post_id".into(),
                to_table: "post".into(),
                to_column: "id".into(),
                more_columns: Vec::new(),
                on_delete: crate::migration::FkAction::NoAction,
                on_update: crate::migration::FkAction::NoAction,
                name: None,
            },
            named_for: "t".into(),
            target_at_run: "post".into(),
        })],
    );
    let msgs = destructive_lines(&diff);
    assert!(
        msgs.iter().any(|m| m.contains("DROP FOREIGN KEY")),
        "{msgs:?}"
    );
}

// A key follows its renamed column: it is removed and added again, and says
// what it said. With another action, it is another key.
#[test]
fn a_key_whose_column_is_renamed_is_neither_dropped_nor_added() {
    use crate::migration::{FkAction, Order, Rename, RenameAnswer, RenameColumn};

    let lines = |renamed: bool, on_delete: FkAction| {
        let before = cascade_fk();
        let mut diff = answered(
            vec![Create::Key(CreateKey {
                table: "t".into(),
                key: ParsedFk {
                    from_column: "other_id".into(),
                    on_delete,
                    ..before.clone()
                },
            })],
            vec![],
            vec![Delete::Key(DeleteKey {
                table: "t".into(),
                named_for: "t".into(),
                target_at_run: before.to_table.clone(),
                key: before,
            })],
        );
        if renamed {
            diff.rename = RenameAnswer(vec![(
                Order::RenameColumns,
                Rename::Column(RenameColumn {
                    table: "t".into(),
                    from: "parent_id".into(),
                    to: "other_id".into(),
                }),
            )]);
        }
        destructive_lines(&diff)
    };
    assert!(lines(true, FkAction::Cascade).is_empty());
    assert_eq!(lines(false, FkAction::Cascade).len(), 2);
    assert_eq!(lines(true, FkAction::SetNull).len(), 1);
}

#[test]
fn non_destructive_change_yields_no_messages() {
    // Adding a nullable column is safe.
    let diff = answered(
        vec![Create::Column(CreateColumn {
            table: "t".into(),
            column: ParsedColumn {
                name: "nickname".into(),
                col_type: crate::migration::ColumnType::String,
                nullable: true,
                ..Default::default()
            },
        })],
        vec![],
        vec![],
    );
    assert!(destructive_lines(&diff).is_empty());
}

// A dropped table is a destructive element like the others, found by the
// same function, and first: a table created is not one, and what goes with
// a dropped table (its columns, its keys) is not told on its own.
#[test]
fn a_dropped_table_is_listed_with_the_other_destructive_elements() {
    use crate::migration::DestructiveItem;

    let column = |name: &str| ParsedColumn {
        name: name.into(),
        ..Default::default()
    };
    let diff = answered(
        vec![Create::Table(CreateTable {
            table: sample_table("plats"),
        })],
        vec![],
        vec![
            Delete::Column(DeleteColumn {
                table: "t".into(),
                column: column("bio"),
            }),
            Delete::Table(DeleteTable {
                table: sample_table("menus"),
            }),
            Delete::Column(DeleteColumn {
                table: "menus".into(),
                column: column("title"),
            }),
        ],
    );

    assert_eq!(
        destructive_items(&diff.create, &diff.rename, &diff.update, &diff.delete),
        [
            DestructiveItem::DropTable {
                table: "menus".into()
            },
            DestructiveItem::DropColumn {
                table: "t".into(),
                column: "bio".into()
            },
        ]
    );
    assert_eq!(
        destructive_lines(&diff),
        [
            "  menus: DROP TABLE (data loss)",
            "  t.bio: DROP COLUMN (data loss)"
        ]
    );
}

// The enums that go with a dropped table: one line per enum, once however
// many columns use it, after the tables' own lines;
// a table with no enum column, and a table that stays, give none.
#[test]
fn a_dropped_table_lists_the_enum_types_that_go_with_it() {
    use runique_i18n::keys::cli::makemigrations::error as key;

    use crate::migration::DestructiveItem;

    let enum_column = |name: &str, of: &str| ParsedColumn {
        name: name.into(),
        enum_name: Some(of.into()),
        enum_string_values: vec!["Big".into(), "Small".into()],
        ..Default::default()
    };
    let table = ParsedSchema {
        table_name: "child".into(),
        columns: vec![
            enum_column("kind", "Kind"),
            enum_column("former_kind", "Kind"),
            enum_column("size", "Size"),
        ],
        ..ParsedSchema::default()
    };
    let gone = |name: &str| {
        Delete::EnumType(crate::migration::DeleteEnumType {
            name: name.into(),
            values: vec!["Big".into(), "Small".into()],
        })
    };
    let diff = answered(
        vec![],
        vec![],
        vec![
            Delete::Table(DeleteTable { table }),
            Delete::Table(DeleteTable {
                table: sample_table("plain"),
            }),
            gone("kind"),
            gone("size"),
        ],
    );

    let dropped_type = |table: &str, enum_name: &str| DestructiveItem::DropEnumType {
        table: table.into(),
        enum_name: enum_name.into(),
    };
    assert_eq!(
        destructive_items(&diff.create, &diff.rename, &diff.update, &diff.delete),
        [
            DestructiveItem::DropTable {
                table: "child".into()
            },
            DestructiveItem::DropTable {
                table: "plain".into()
            },
            dropped_type("child", "kind"),
            dropped_type("child", "size"),
        ]
    );
    assert_eq!(
        destructive_lines(&diff),
        [
            tf(key::DESTRUCTIVE_DROP_TABLE, &["child"]),
            tf(key::DESTRUCTIVE_DROP_TABLE, &["plain"]),
            tf(key::DESTRUCTIVE_DROP_ENUM_TYPE, &["child", "kind"]),
            tf(key::DESTRUCTIVE_DROP_ENUM_TYPE, &["child", "size"]),
        ]
    );

    let stays = answered(
        vec![],
        vec![],
        vec![Delete::Column(DeleteColumn {
            table: "child".into(),
            column: enum_column("kind", "Kind"),
        })],
    );
    assert_eq!(
        destructive_lines(&stays),
        [tf(key::DESTRUCTIVE_DROP_COLUMN, &["child", "kind"])]
    );
}

// A merge is one line, however many columns use the enum, about the first
// table that does; a value taken out with no word on its rows, and a merge
// no column is concerned by, give none.
#[test]
fn a_merged_enum_value_is_listed_once_with_its_columns() {
    use runique_i18n::keys::cli::makemigrations::error as key;

    let removed = |change_to: Option<&str>, places: &[(&str, &str)]| {
        answered(
            vec![],
            vec![],
            vec![Delete::EnumValue(DeleteEnumValue {
                enum_name: "genre".into(),
                value: "Poesie".into(),
                change_to: change_to.map(str::to_string),
                places: places
                    .iter()
                    .map(|(table, column)| EnumPlace {
                        table: (*table).into(),
                        column: (*column).into(),
                    })
                    .collect(),
            })],
        )
    };
    let places = [("books", "genre"), ("books_genres", "value")];

    let merged = removed(Some("Roman"), &places);
    assert_eq!(
        destructive_lines(&merged),
        [tf(
            key::DESTRUCTIVE_MERGE_ENUM_VALUE,
            &[
                "genre",
                "Poesie",
                "Roman",
                "books.genre, books_genres.value"
            ]
        )]
    );
    let items = destructive_items(
        &merged.create,
        &merged.rename,
        &merged.update,
        &merged.delete,
    );
    assert_eq!(items[0].table(), "books");

    assert!(destructive_lines(&removed(None, &places)).is_empty());
    assert!(destructive_lines(&removed(Some("Roman"), &[])).is_empty());
}
