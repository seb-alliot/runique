use crate::{db::DatabaseEngine, migration::tests::*};

// ── Enum value DROP: WARNING (up) + re-add (down), Postgres only ──

#[test]
fn enum_value_drop_warns_up_and_readds_down_on_postgres() {
    let removed = [DeleteEnumValue {
        enum_name: "status".into(),
        value: "Legacy".into(),
        change_to: None,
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

// A value merged into another says which one its rows take, on every engine,
// and `down` still gives the type its value back.
#[test]
fn a_merged_value_names_the_value_its_rows_take() {
    let removed = [DeleteEnumValue {
        enum_name: "status".into(),
        value: "Legacy".into(),
        change_to: Some("Current".into()),
    }];
    for engine in [
        DatabaseEngine::PostgreSQL,
        DatabaseEngine::MySQL,
        DatabaseEngine::SQLite,
    ] {
        let sql = generate_enum_alter_file("status", &[], &[], &removed, EnumStorage::of(&engine));
        let (up, down) = up_down(&sql);
        assert!(
            up.contains(r#"// WARNING: value "Legacy" removed from "status", its rows are to take "Current""#),
            "{up}"
        );
        assert_eq!(
            down.contains("add_enum_value"),
            matches!(engine, DatabaseEngine::PostgreSQL),
            "{down}"
        );
    }
}
