use crate::{db::DatabaseEngine, migration::tests::*};

// ── Enum value DROP: WARNING (up) + re-add (down), Postgres only ──

#[test]
fn enum_value_drop_warns_up_and_readds_down_on_postgres() {
    let removed = [DeleteEnumValue {
        enum_name: "status".into(),
        value: "Legacy".into(),
        change_to: None,
        places: Vec::new(),
    }];
    let file = |engine: &DatabaseEngine| {
        generate_enum_alter_file("status", &[], &[], &removed, EnumStorage::of(engine))
    };
    let sql = file(&DatabaseEngine::PostgreSQL);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains("WARNING: value \"Legacy\" removed"),
        "up warning:\n{up}"
    );
    assert!(
        down.contains(
            r#"runique_cli::migration::runtime::add_enum_value(manager, "status", "Legacy").await?;"#
        ),
        "down must give the type its value again, through the runtime:\n{down}"
    );
    // Where the column is text there is no list to give the value to.
    for engine in [DatabaseEngine::MySQL, DatabaseEngine::SQLite] {
        let sql = file(&engine);
        let (up, down) = up_down(&sql);
        assert!(up.contains("WARNING: value \"Legacy\" removed"), "{up}");
        assert!(!down.contains("add_enum_value"), "{down}");
    }
}

// A value merged into another is run on every engine, with the columns that
// hold it; `down` gives the type its value back, and the file says that the
// rows don't follow.
#[test]
fn a_merged_value_is_run_and_the_file_says_what_down_leaves() {
    let removed = [DeleteEnumValue {
        enum_name: "status".into(),
        value: "Legacy".into(),
        change_to: Some("Current".into()),
        places: vec![EnumPlace {
            table: "post".into(),
            column: "status".into(),
        }],
    }];
    for engine in [
        DatabaseEngine::PostgreSQL,
        DatabaseEngine::MySQL,
        DatabaseEngine::SQLite,
    ] {
        let sql = generate_enum_alter_file("status", &[], &[], &removed, EnumStorage::of(&engine));
        let (up, down) = up_down(&sql);
        assert!(
            up.contains(
                r#"runique_cli::migration::runtime::merge_enum_value(manager, "status", "Legacy", "Current", &[("post", "status")]).await?;"#
            ),
            "{up}"
        );
        assert!(up.contains("they stay on \"Current\""), "{up}");
        assert_eq!(
            down.contains("add_enum_value"),
            matches!(engine, DatabaseEngine::PostgreSQL),
            "{down}"
        );
    }
}
