use crate::migration::tests::*;

// ── FK snapshot round-trip is stable ──

#[test]
fn fk_round_trip_is_stable() {
    let schema = ParsedSchema {
        table_name: "comment".into(),
        primary_key: Some(ParsedColumn {
            name: "id".into(),
            col_type: crate::migration::ColumnType::Integer,
            ..Default::default()
        }),
        key_columns: vec![],
        columns: vec![ParsedColumn {
            name: "post_id".into(),
            col_type: crate::migration::ColumnType::Integer,
            ..Default::default()
        }],
        foreign_keys: vec![ParsedFk {
            from_column: "post_id".into(),
            to_table: "post".into(),
            to_column: "id".into(),
            more_columns: Vec::new(),
            on_delete: crate::migration::FkAction::Cascade,
            on_update: crate::migration::FkAction::NoAction,
            name: None,
        }],
        indexes: vec![],
        extensions: Vec::new(),
    };
    let snapshot = generate_snapshot_file(&schema);
    let reparsed = parse_seaorm_source(&snapshot).expect("snapshot should reparse");
    let diff = compare(&reparsed, &schema);
    assert!(
        diff.create.keys().is_empty() && diff.delete.keys().is_empty(),
        "FK round-trip not stable: {diff:?}"
    );
}

// The snapshot gives back the name of the model, and none when the name is
// the one built from the tables.
#[test]
fn fk_name_round_trips_only_when_the_model_gives_it() {
    let source = |name: &str| {
        format!(
            r#"model! {{ Post, table: "posts", pk: id => i32, {{ author_id: int [required] }}, relations: {{ belongs_to: users via author_id [cascade]{name} }} }}"#
        )
    };
    for (name, expected) in [("", None), (r#" as "by_author""#, Some("by_author"))] {
        let schema = parse_model(&source(name));
        assert_eq!(schema.foreign_keys[0].name.as_deref(), expected);
        let reparsed = parse_seaorm_source(&generate_snapshot_file(&schema)).expect("snapshot");
        assert_eq!(reparsed.foreign_keys[0].name.as_deref(), expected);
    }
}

// Every column of a key of several comes back beside the one it refers to.
#[test]
fn a_foreign_key_of_several_columns_round_trips() {
    let schema = parse_model(
        r#"model! { Battle, table: "battles", columns: camelCase, pk: id => i32, { guild_id: text [required], user_id: text [required], round: int [required] }, relations: { belongs_to: member via (guild_id, user_id, round) to (guild, player, number) [cascade, set_default] } }"#,
    );
    let key = &schema.foreign_keys[0];
    let columns = [
        ("guildId", "guild"),
        ("userId", "player"),
        ("round", "number"),
    ];
    assert!(key.columns().eq(columns));
    assert_eq!(key.name, None);
    let reparsed = parse_seaorm_source(&generate_snapshot_file(&schema)).expect("snapshot");
    assert_eq!(reparsed.foreign_keys, schema.foreign_keys);
    assert_eq!(reparsed.indexes, schema.indexes);
}

// Its index starts with its columns, in their order: one that is there
// serves, one of the first column alone doesn't.
#[test]
fn a_foreign_key_of_several_columns_has_one_index() {
    let indexes = |pk: &str, meta: &str| -> Vec<Vec<String>> {
        parse_model(&format!(
            r#"model! {{ Battle, table: "battles", pk: {pk}, {{ a: int [required], b: int [required], c: int [required] }}, relations: {{ belongs_to: member via (a, b) to (x, y) [cascade] }}, meta: {{ {meta} }} }}"#
        ))
        .indexes
        .into_iter()
        .map(|index| index.columns)
        .collect()
    };
    assert_eq!(indexes("id => i32", ""), [["a", "b"]]);
    assert_eq!(indexes("(a, b, c)", ""), Vec::<Vec<String>>::new());
    assert_eq!(indexes("(a, c)", ""), [["a", "b"]]);
    assert_eq!(
        indexes("id => i32", "indexes: [(a, b, c)]"),
        [["a", "b", "c"]]
    );
    assert_eq!(
        indexes("id => i32", "indexes: [(b, a)]"),
        [["b", "a"], ["a", "b"]]
    );
}

// The key keeps its order, which isn't the one of the columns.
#[test]
fn a_primary_key_of_several_columns_round_trips() {
    let schema = parse_model(
        r#"model! { DayStat, table: "day_stats", pk: (guild_id, day), { day: date [required], total: int [required], guild_id: text [required] } }"#,
    );
    assert_eq!(schema.primary_key, None);
    assert_eq!(schema.key_columns, ["guild_id", "day"]);
    let reparsed = parse_seaorm_source(&generate_snapshot_file(&schema)).expect("snapshot");
    assert_eq!(reparsed.primary_key, None);
    assert_eq!(reparsed.key_columns, schema.key_columns);
    assert_eq!(reparsed.columns, schema.columns);
}

#[test]
fn fk_is_inlined_in_create_table_on_every_engine() {
    // SQLite cannot ALTER-ADD FKs, so they must be inlined in CREATE TABLE — and since
    // a migration file is fixed forever once committed, `generate_create_file` inlines
    // on every engine rather than deciding at generation time (same reasoning as the
    // enum/trigger runtime-guard fixes: no separate relations migration any more).
    let schema = ParsedSchema {
        table_name: "comment".into(),
        primary_key: Some(ParsedColumn {
            name: "id".into(),
            col_type: crate::migration::ColumnType::Integer,
            ..Default::default()
        }),
        key_columns: vec![],
        columns: vec![ParsedColumn {
            name: "post_id".into(),
            col_type: crate::migration::ColumnType::Integer,
            ..Default::default()
        }],
        foreign_keys: vec![ParsedFk {
            from_column: "post_id".into(),
            to_table: "post".into(),
            to_column: "id".into(),
            more_columns: Vec::new(),
            on_delete: crate::migration::FkAction::Cascade,
            on_update: crate::migration::FkAction::NoAction,
            name: None,
        }],
        indexes: vec![],
        extensions: Vec::new(),
    };

    let sqlite = generate_create_file(&schema);
    assert!(
        sqlite.contains(".foreign_key("),
        "SQLite must inline FK in CREATE:\n{sqlite}"
    );
    assert!(
        sqlite.contains(r#".from(Alias::new("comment"), Alias::new("post_id"))"#),
        "inline FK from clause:\n{sqlite}"
    );
    assert!(
        sqlite.contains(".on_delete(ForeignKeyAction::Cascade)"),
        "inline FK action:\n{sqlite}"
    );

    let pg = generate_create_file(&schema);
    assert!(
        pg.contains(".foreign_key("),
        "PG must also inline FK in CREATE:\n{pg}"
    );

    // The snapshot never inlines (keeps round-trip stable).
    let snap = generate_snapshot_file(&schema);
    assert!(
        !snap.contains(".foreign_key("),
        "snapshot must not inline FK:\n{snap}"
    );
}
