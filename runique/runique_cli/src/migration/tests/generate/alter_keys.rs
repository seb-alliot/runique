use crate::migration::tests::*;

// ── ALTER: add / drop FK (up + down) ──

#[test]
fn alter_add_fk_up_creates_down_drops() {
    let diff = Diff {
        create: created_of(vec![added_key(fk("post_id", "post"))]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(up.contains("runtime::add_foreign_key("), "up:\n{up}");
    assert!(up.contains(r#".name("t_post_id_post_fkey")"#), "up:\n{up}");
    assert!(
        down.contains("runtime::remove_foreign_key(")
            && down.contains(r#".name("t_post_id_post_fkey")"#),
        "down:\n{down}"
    );
}

#[test]
fn alter_drop_fk_up_drops_down_creates() {
    let diff = Diff {
        delete: deleted_of(vec![dropped_key(fk("post_id", "post"))]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    let (up, down) = up_down(&sql);
    assert!(
        up.contains("runtime::remove_foreign_key(")
            && up.contains(r#".name("t_post_id_post_fkey")"#),
        "up:\n{up}"
    );
    assert!(down.contains("runtime::add_foreign_key("), "down:\n{down}");
}
