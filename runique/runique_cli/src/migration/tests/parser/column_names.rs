use crate::migration::tests::*;

// ── Columns named otherwise than their fields: `columns:` and `[column: "…"]` ──

const GUILD: &str = r#"
use runique::prelude::*;
model! {
    Guild,
    table: "guilds",
    columns: camelCase,
    pk: guild_id => Pk,
    {
        access_type: text [unique],
        owner_id: Pk [required],
        kind: text [column: "type"],
    },
    relations: {
        belongs_to: Member via owner_id [cascade],
    },
    meta: {
        unique_together: [(owner_id, kind)],
        indexes: [(kind) as "guilds_kind_idx"],
    }
}
"#;

const PLAIN: &str = r#"
use runique::prelude::*;
model! {
    Guild,
    table: "guilds",
    pk: guild_id => Pk,
    {
        access_type: text,
    }
}
"#;

const RENAMED: &str = r#"
use runique::prelude::*;
model! {
    Guild,
    table: "guilds",
    pk: guild_id => Pk,
    {
        access_type: text [column: "accessType", changed_from: "access_type"],
    }
}
"#;

#[test]
fn the_migration_writes_the_names_of_the_columns() {
    let schema = parse_model(GUILD);
    assert_eq!(schema.primary_key.as_ref().unwrap().name, "guildId");
    let columns: Vec<&str> = schema.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(columns, ["accessType", "ownerId", "type"]);
    assert_eq!(schema.foreign_keys[0].from_column, "ownerId");
    let indexes: Vec<(&str, Vec<&str>)> = schema
        .indexes
        .iter()
        .map(|i| {
            (
                i.name.as_str(),
                i.columns.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        indexes,
        [
            ("guilds_ownerId_type_uniq", vec!["ownerId", "type"]),
            ("guilds_kind_idx", vec!["type"]),
        ],
        "the key's column already starts an index"
    );

    let sql = generate_create_file(&schema);
    for column in ["guildId", "accessType", "ownerId", "type"] {
        assert!(sql.contains(&format!("Alias::new({column:?})")), "{sql}");
    }
    for field in ["guild_id", "access_type", "owner_id", "kind"] {
        assert!(!sql.contains(&format!("Alias::new({field:?})")), "{sql}");
    }
}

#[test]
fn a_column_named_from_its_former_name_is_renamed() {
    let diff = compare(&parse_model(PLAIN), &parse_model(RENAMED));
    assert_eq!(
        diff.rename.columns(),
        [RenameColumn {
            table: "guilds".into(),
            from: "access_type".into(),
            to: "accessType".into(),
        }]
    );
    assert!(diff.create.columns().is_empty());
    assert!(diff.delete.columns().is_empty());
}
