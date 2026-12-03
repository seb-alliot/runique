use crate::migration::tests::*;

// ── Column rename via `[changed_from: "old"]` ──

const COL_BEFORE: &str = r#"
use runique::prelude::*;
model! {
    Person,
    table: "person",
    pk: id => Pk,
    {
        job_title: text [nullable],
        age: int [nullable],
    }
}
"#;

const COL_RENAMED: &str = r#"
use runique::prelude::*;
model! {
    Person,
    table: "person",
    pk: id => Pk,
    {
        title: text [nullable, changed_from: "job_title"],
        age: int [nullable],
    }
}
"#;

const COL_NO_HINT: &str = r#"
use runique::prelude::*;
model! {
    Person,
    table: "person",
    pk: id => Pk,
    {
        title: text [nullable],
        age: int [nullable],
    }
}
"#;

#[test]
fn column_rename_is_detected_via_hint() {
    let diff = compare(&parse_model(COL_BEFORE), &parse_model(COL_RENAMED));
    assert_eq!(
        diff.rename.columns(),
        [RenameColumn {
            table: "person".into(),
            from: "job_title".into(),
            to: "title".into(),
        }]
    );
    assert!(
        diff.create.columns().is_empty(),
        "rename must not add: {:?}",
        diff.create.columns()
    );
    assert!(
        diff.delete.columns().is_empty(),
        "rename must not drop: {:?}",
        diff.delete.columns()
    );
}

#[test]
fn column_rename_without_hint_is_drop_add() {
    // No `changed_from` → the diff cannot guess intent: it's a destructive drop + add.
    let diff = compare(&parse_model(COL_BEFORE), &parse_model(COL_NO_HINT));
    assert!(diff.rename.columns().is_empty());
    assert!(
        diff.create
            .columns()
            .iter()
            .any(|c| c.column.name == "title")
    );
    assert!(
        diff.delete
            .columns()
            .iter()
            .any(|c| c.column.name == "job_title")
    );
}

#[test]
fn column_rename_sql_is_portable_across_engines() {
    // RENAME COLUMN is supported by PG / MySQL / SQLite → same builder for all.
    let diff = compare(&parse_model(COL_BEFORE), &parse_model(COL_RENAMED));
    let sql = alter_file("person", &diff);
    assert!(
        sql.contains(r#".rename_column(Alias::new("job_title"), Alias::new("title"))"#),
        "RENAME COLUMN missing:\n{sql}"
    );
    assert!(!sql.contains("drop_column"), "rename must not DROP:\n{sql}");
    assert!(!sql.contains("add_column"), "rename must not ADD:\n{sql}");
}

#[test]
fn column_rename_down_reverses() {
    let diff = compare(&parse_model(COL_BEFORE), &parse_model(COL_RENAMED));
    let sql = alter_file("person", &diff);
    let down = sql.split("async fn down").nth(1).unwrap_or("");
    assert!(
        down.contains(r#".rename_column(Alias::new("title"), Alias::new("job_title"))"#),
        "down must reverse the rename:\n{sql}"
    );
}

#[test]
fn outdated_changed_from_becomes_an_add() {
    // If the old column still exists (stale hint), do NOT rename — treat `title` as a new column.
    let diff = compare(&parse_model(COL_NO_HINT), &parse_model(COL_RENAMED));
    // prev has `title`+`age`, curr has `title`(changed_from job_title)+`age`.
    // job_title is absent from prev → guard fails → no rename.
    assert!(
        diff.rename.columns().is_empty(),
        "stale hint must not rename: {:?}",
        diff.rename.columns()
    );
}

const EXTEND_COL_BEFORE: &str = r#"
use runique::prelude::*;
extend! {
    table: "eihwaz_users",
    fields: {
        job_title: text [nullable],
    }
}
"#;

const EXTEND_COL_RENAMED: &str = r#"
use runique::prelude::*;
extend! {
    table: "eihwaz_users",
    fields: {
        title: text [nullable, changed_from: "job_title"],
    }
}
"#;

#[test]
fn extend_column_rename_is_detected() {
    let prev = parse_extend_blocks_from_source(EXTEND_COL_BEFORE)
        .unwrap()
        .remove(0);
    let curr = parse_extend_blocks_from_source(EXTEND_COL_RENAMED)
        .unwrap()
        .remove(0);
    let diff = compare(&prev, &curr);
    assert_eq!(
        diff.rename.columns(),
        [RenameColumn {
            table: "eihwaz_users".into(),
            from: "job_title".into(),
            to: "title".into(),
        }]
    );
    assert!(diff.create.columns().is_empty());
    assert!(diff.delete.columns().is_empty());
    let sql = alter_file("eihwaz_users", &diff);
    assert!(
        sql.contains(r#".rename_column(Alias::new("job_title"), Alias::new("title"))"#),
        "extend rename must emit RENAME COLUMN:\n{sql}"
    );
}
