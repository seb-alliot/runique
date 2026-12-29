use crate::migration::tests::*;

// ── ALTER: add / drop index (up + down) ──

#[test]
fn alter_add_unique_index_up_creates_down_drops() {
    let diff = Diff {
        create: created_of(vec![added_index(ParsedIndex {
            name: "idx_t_email".into(),
            columns: vec!["email".into()],
            unique: true,
            ..ParsedIndex::default()
        })]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(up.contains(".create_index("), "up:\n{up}");
    assert!(up.contains(r#".name("idx_t_email")"#), "up:\n{up}");
    assert!(up.contains(".unique()"), "unique index:\n{up}");
    assert!(
        down.contains(r#"runtime::drop_index(manager, "t", "idx_t_email")"#),
        "down:\n{down}"
    );
}

#[test]
fn alter_drop_index_up_drops_down_recreates() {
    let diff = Diff {
        delete: deleted_of(vec![dropped_index(ParsedIndex {
            name: "idx_t_slug".into(),
            columns: vec!["slug".into()],
            unique: false,
            ..ParsedIndex::default()
        })]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains(r#"runtime::drop_index(manager, "t", "idx_t_slug")"#),
        "up:\n{up}"
    );
    assert!(down.contains(".create_index("), "down:\n{down}");
    assert!(
        !down.contains(".unique()"),
        "non-unique index must not be unique on recreate:\n{down}"
    );
}
