use crate::migration::tests::*;

// ── Destructive guard ──

fn cascade_key_on(created_table: bool) -> Diff {
    let mut create = vec![Create::Key(CreateKey {
        table: "t".into(),
        key: cascade_fk(),
    })];
    if created_table {
        create.push(Create::Table(CreateTable {
            table: sample_table("t"),
        }));
    }
    answered(create, vec![], vec![])
}

#[test]
fn cascade_fk_on_new_table_is_not_destructive() {
    assert!(
        destructive_lines(&cascade_key_on(true)).is_empty(),
        "CASCADE FK on a brand-new table must not be flagged destructive"
    );
}

#[test]
fn cascade_fk_on_existing_table_is_destructive() {
    let msgs = destructive_lines(&cascade_key_on(false));
    assert!(
        msgs.iter().any(|m| m.contains("CASCADE")),
        "CASCADE FK on an existing table must be flagged: {msgs:?}"
    );
}

#[test]
fn drop_column_is_destructive() {
    let diff = answered(
        vec![],
        vec![],
        vec![Delete::Column(DeleteColumn {
            table: "t".into(),
            column: ParsedColumn {
                name: "removed".into(),
                ..Default::default()
            },
        })],
    );
    let msgs = destructive_lines(&diff);
    assert!(
        msgs.iter().any(|m| m.contains("DROP COLUMN")),
        "dropping a column must be flagged: {msgs:?}"
    );
}
