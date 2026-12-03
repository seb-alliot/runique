use crate::migration::tests::*;

// ── Multiple renames in one ALTER ──

#[test]
fn multiple_column_renames_all_emitted() {
    let diff = Diff {
        rename: renamed_of(vec![
            renamed_column("first", "given_name"),
            renamed_column("last", "family_name"),
        ]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    assert!(
        sql.contains(r#".rename_column(Alias::new("first"), Alias::new("given_name"))"#),
        "{sql}"
    );
    assert!(
        sql.contains(r#".rename_column(Alias::new("last"), Alias::new("family_name"))"#),
        "{sql}"
    );
}
