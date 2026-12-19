use crate::migration::tests::*;

// ── ALTER: add / drop / modify column (up + down) ──

#[test]
fn alter_add_column_up_adds_down_drops() {
    let diff = Diff {
        create: created_of(vec![added_column(ParsedColumn {
            name: "nickname".into(),
            col_type: crate::migration::ColumnType::String,
            nullable: true,
            ..Default::default()
        })]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains(r#".add_column(ColumnDef::new(Alias::new("nickname")).string().null())"#),
        "up:\n{up}"
    );
    assert!(
        down.contains(r#"runtime::drop_column(manager, "t", "nickname")"#),
        "down:\n{down}"
    );
}

#[test]
fn alter_drop_column_up_drops_down_recreates() {
    let diff = Diff {
        delete: deleted_of(vec![dropped_column(ParsedColumn {
            name: "legacy".into(),
            col_type: crate::migration::ColumnType::Integer,
            ..Default::default()
        })]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains(r#"runtime::drop_column(manager, "t", "legacy")"#),
        "up:\n{up}"
    );
    assert!(
        down.contains(r#".add_column(ColumnDef::new(Alias::new("legacy")).integer()"#),
        "down must recreate the dropped column:\n{down}"
    );
}

#[test]
fn alter_type_change_modifies_and_reverses() {
    let old = ParsedColumn {
        name: "age".into(),
        col_type: crate::migration::ColumnType::Integer,
        ..Default::default()
    };
    let new = ParsedColumn {
        name: "age".into(),
        col_type: crate::migration::ColumnType::BigInteger,
        ..Default::default()
    };
    let diff = Diff {
        update: updated_of(vec![updated_column(old, new)]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains(
            r#".modify_column(ColumnDef::new(Alias::new("age")).big_integer().not_null())"#
        ),
        "up:\n{up}"
    );
    assert!(
        down.contains(r#".modify_column(ColumnDef::new(Alias::new("age")).integer().not_null())"#),
        "down must restore the former type:\n{down}"
    );
}

#[test]
fn alter_nullable_to_not_null_modifies_and_reverses() {
    // Same type, nullable → not_null is applied via modify_column (down restores nullable).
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
    let diff = Diff {
        update: updated_of(vec![updated_column(old, new)]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains(r#".modify_column(ColumnDef::new(Alias::new("bio")).string().not_null())"#),
        "up:\n{up}"
    );
    assert!(
        down.contains(r#".modify_column(ColumnDef::new(Alias::new("bio")).string().null())"#),
        "down must restore nullable:\n{down}"
    );
}
