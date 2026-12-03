use crate::migration::tests::*;

// ── ALTER: multiple added columns ──

#[test]
fn alter_multiple_added_columns_all_present() {
    let diff = Diff {
        create: created_of(vec![
            added_column(ParsedColumn {
                name: "a".into(),
                col_type: crate::migration::ColumnType::Integer,
                nullable: true,
                ..Default::default()
            }),
            added_column(ParsedColumn {
                name: "b".into(),
                col_type: crate::migration::ColumnType::String,
                nullable: true,
                ..Default::default()
            }),
        ]),
        ..Diff::default()
    };
    let sql = alter_file("t", &diff);
    assert!(
        sql.contains(r#".add_column(ColumnDef::new(Alias::new("a")).integer().null())"#),
        "{sql}"
    );
    assert!(
        sql.contains(r#".add_column(ColumnDef::new(Alias::new("b")).string().null())"#),
        "{sql}"
    );
}
