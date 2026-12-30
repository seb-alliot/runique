use crate::migration::tests::*;

// ── Enum value DROP: WARNING (up) + re-add (down) ──

#[test]
fn enum_value_drop_warns_up_and_readds_down() {
    let removed = [DeleteEnumValue {
        enum_name: "status".into(),
        value: "Legacy".into(),
        change_to: None,
        places: Vec::new(),
    }];
    let sql = generate_enum_alter_file(&[], &[], &removed);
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
    let sql = generate_enum_alter_file(&[], &[], &removed);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains(
            r#"runique_cli::migration::runtime::merge_enum_value(manager, "status", "Legacy", "Current", &[("post", "status")]).await?;"#
        ),
        "{up}"
    );
    assert!(up.contains("they stay on \"Current\""), "{up}");
    assert!(down.contains("add_enum_value"), "{down}");
}
