//! Tests — Migration Diff + update_migration_lib
//! Couvre : diff_schemas, db_columns, Changes::is_empty, update_migration_lib

use runique_cli::migration::{
    Create, CreateEnumType, CreateFound, DeleteFound, Rename, RenameEnumValue, RenameFound,
    db_columns, diff_schemas, enums_of_schemas, previous_enums,
    types::{EnumPlace, ParsedColumn, ParsedEnum, ParsedSchema},
    update_migration_lib,
};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn col(name: &str, col_type: &str) -> ParsedColumn {
    ParsedColumn {
        name: name.to_string(),
        col_type: runique_cli::migration::ColumnType::from_name(col_type)
            .expect("the name of a column type"),
        ..ParsedColumn::default()
    }
}

fn col_nullable(name: &str, col_type: &str) -> ParsedColumn {
    ParsedColumn {
        nullable: true,
        ..col(name, col_type)
    }
}

fn col_ignored(name: &str, col_type: &str) -> ParsedColumn {
    ParsedColumn {
        ignored: true,
        ..col(name, col_type)
    }
}

fn schema(table: &str, pk_name: &str, columns: Vec<ParsedColumn>) -> ParsedSchema {
    ParsedSchema {
        table_name: table.to_string(),
        primary_key: Some(col(pk_name, "Integer")),
        columns,
        foreign_keys: vec![],
        indexes: vec![],
    }
}

// ── db_columns ────────────────────────────────────────────────────────────────

#[test]
fn test_db_columns_excludes_pk() {
    let s = schema(
        "users",
        "id",
        vec![col("id", "Integer"), col("name", "String")],
    );
    let cols = db_columns(&s);
    assert!(!cols.iter().any(|c| c.name == "id"), "PK doit être exclue");
    assert!(cols.iter().any(|c| c.name == "name"));
}

#[test]
fn test_db_columns_excludes_ignored() {
    let s = schema(
        "users",
        "id",
        vec![col("name", "String"), col_ignored("created_at", "DateTime")],
    );
    let cols = db_columns(&s);
    assert!(
        !cols.iter().any(|c| c.name == "created_at"),
        "ignored doit être exclu"
    );
}

#[test]
fn test_db_columns_returns_normal_columns() {
    let s = schema(
        "users",
        "id",
        vec![col("username", "String"), col("email", "String")],
    );
    let cols = db_columns(&s);
    assert_eq!(cols.len(), 2);
}

#[test]
fn test_db_columns_empty_schema() {
    let s = schema("users", "id", vec![]);
    assert!(db_columns(&s).is_empty());
}

// ── Changes::is_empty ─────────────────────────────────────────────────────────

#[test]
fn test_changes_is_empty_when_no_changes() {
    let s = schema("blog", "id", vec![col("title", "String")]);
    let changes = diff_schemas(&s, &s);
    assert!(changes.is_empty());
}

#[test]
fn test_changes_not_empty_for_new_table() {
    let s = schema("blog", "id", vec![col("title", "String")]);
    let empty = ParsedSchema {
        table_name: "blog".to_string(),
        primary_key: Some(col("id", "Integer")),
        columns: vec![],
        foreign_keys: vec![],
        indexes: vec![],
    };
    let changes = diff_schemas(&empty, &s);
    assert!(!changes.is_empty());
}

// ── diff_schemas ──────────────────────────────────────────────────────────────

#[test]
fn test_diff_no_changes_identical_schemas() {
    let s = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("views", "Integer")],
    );
    let changes = diff_schemas(&s, &s);
    assert!(changes.added_columns.is_empty());
    assert!(changes.dropped_columns.is_empty());
    assert!(changes.modified_columns.is_empty());
}

#[test]
fn test_diff_detects_added_column() {
    let prev = schema("blog", "id", vec![col("title", "String")]);
    let curr = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("views", "Integer")],
    );
    let changes = diff_schemas(&prev, &curr);
    assert_eq!(changes.added_columns.len(), 1);
    assert_eq!(changes.added_columns[0].name, "views");
}

#[test]
fn test_diff_detects_dropped_column() {
    let prev = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("views", "Integer")],
    );
    let curr = schema("blog", "id", vec![col("title", "String")]);
    let changes = diff_schemas(&prev, &curr);
    assert_eq!(changes.dropped_columns.len(), 1);
    assert_eq!(changes.dropped_columns[0].name, "views");
}

#[test]
fn test_diff_detects_type_change() {
    let prev = schema("blog", "id", vec![col("views", "Integer")]);
    let curr = schema("blog", "id", vec![col("views", "BigInteger")]);
    let changes = diff_schemas(&prev, &curr);
    assert_eq!(changes.modified_columns.len(), 1);
    let (old, new) = &changes.modified_columns[0];
    assert_eq!(old.col_type, "Integer");
    assert_eq!(new.col_type, "BigInteger");
}

#[test]
fn test_diff_detects_nullable_change() {
    let prev = schema("blog", "id", vec![col("summary", "String")]);
    let curr = schema("blog", "id", vec![col_nullable("summary", "String")]);
    let changes = diff_schemas(&prev, &curr);
    assert_eq!(changes.modified_columns.len(), 1);
}

#[test]
fn test_diff_multiple_changes() {
    let prev = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("old_field", "String")],
    );
    let curr = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("new_field", "Integer")],
    );
    let changes = diff_schemas(&prev, &curr);
    assert_eq!(changes.added_columns.len(), 1, "new_field ajouté");
    assert_eq!(changes.dropped_columns.len(), 1, "old_field supprimé");
    assert!(!changes.is_empty());
}

// ── Les valeurs d'un enum : comparées par enum, plus par table ───────────────

/// L'enum de `schema`, tel que `makemigrations` le trouve.
fn enum_of(schema: &ParsedSchema) -> ParsedEnum {
    enums_of_schemas(std::slice::from_ref(schema)).remove(0)
}

/// Ce que les trois variantes trouvent dans les enums, `rename` en premier.
fn found(
    previous: &[ParsedEnum],
    current: &[ParsedEnum],
) -> (RenameFound, CreateFound, DeleteFound) {
    let renamed = RenameFound::collect_enums(previous, current);
    let created = CreateFound::collect_enums(previous, current, &renamed);
    let deleted = DeleteFound::collect_enums(previous, current, &renamed);
    (renamed, created, deleted)
}

fn col_enum(name: &str, enum_name: &str, values: &[&str]) -> ParsedColumn {
    ParsedColumn {
        enum_name: Some(enum_name.to_string()),
        enum_string_values: values.iter().map(|s| s.to_string()).collect(),
        ..col(name, "String")
    }
}

#[test]
fn test_diff_enum_values_identiques_pas_de_rename() {
    let vals = &["Draft", "Published"];
    let prev = schema("articles", "id", vec![col_enum("status", "Status", vals)]);
    let curr = schema("articles", "id", vec![col_enum("status", "Status", vals)]);
    let (renamed, created, deleted) = found(&[enum_of(&prev)], &[enum_of(&curr)]);
    assert!(
        renamed.0.is_empty() && created.0.is_empty() && deleted.0.is_empty(),
        "Valeurs identiques → rien à migrer"
    );
}

#[test]
fn test_diff_enum_values_changees_genere_rename() {
    let prev = schema(
        "articles",
        "id",
        vec![col_enum("status", "Status", &["Ajoute", "Fix"])],
    );
    let curr = schema(
        "articles",
        "id",
        vec![col_enum("status", "Status", &["Ajouté", "Fix"])],
    );
    let (renamed, created, deleted) = found(&[enum_of(&prev)], &[enum_of(&curr)]);
    assert_eq!(
        renamed.0,
        [Rename::EnumValue(RenameEnumValue {
            enum_name: "status".to_string(),
            from: "Ajoute".to_string(),
            to: "Ajouté".to_string(),
            places: vec![EnumPlace {
                table: "articles".to_string(),
                column: "status".to_string()
            }]
        })]
    );
    assert!(created.0.is_empty() && deleted.0.is_empty());
    // La table, elle, n'a rien à migrer : la valeur appartient à l'enum.
    assert!(diff_schemas(&prev, &curr).is_empty());
}

#[test]
fn test_diff_enum_plusieurs_valeurs_changees() {
    let prev = schema(
        "articles",
        "id",
        vec![col_enum("status", "Status", &["v1", "v2", "v3"])],
    );
    let curr = schema(
        "articles",
        "id",
        vec![col_enum("status", "Status", &["V1", "V2", "v3"])],
    );
    let (renamed, _, _) = found(&[enum_of(&prev)], &[enum_of(&curr)]);
    assert_eq!(renamed.0.len(), 2);
}

#[test]
fn test_diff_enum_renames_in_changes_not_empty() {
    let prev = schema(
        "articles",
        "id",
        vec![col_enum("status", "Status", &["old"])],
    );
    let curr = schema(
        "articles",
        "id",
        vec![col_enum("status", "Status", &["new"])],
    );
    let (renamed, _, _) = found(&[enum_of(&prev)], &[enum_of(&curr)]);
    assert!(
        !renamed.0.is_empty(),
        "Des renames → quelque chose à migrer"
    );
}

#[test]
fn test_diff_string_devenu_enum_pas_de_value_add() {
    // Bug J (2026-09-01) : une colonne string qui devient un enum ne doit
    // jamais être vue comme "valeurs ajoutées à un enum existant" — l'enum
    // lui-même n'a jamais été créé (`CREATE TYPE`), donc générer
    // `ALTER TYPE ... ADD VALUE` planterait à l'exécution. C'est un vrai
    // changement de type, laissé au chemin générique `modified_columns`
    // (avertissement, migration manuelle) comme tout autre type change risqué.
    let prev = schema("cour_block", "id", vec![col("block_type", "String")]);
    let curr = schema(
        "cour_block",
        "id",
        vec![col_enum("block_type", "CourBlockType", &["text", "code"])],
    );
    let changes = diff_schemas(&prev, &curr);
    // L'enum n'existait pas : il est créé, avec ses valeurs, jamais
    // « modifié » par des ajouts.
    let before = previous_enums(std::slice::from_ref(&prev), &[]);
    assert!(before.is_empty(), "aucun enum avant : {before:?}");
    let declared = enums_of_schemas(std::slice::from_ref(&curr));
    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(
        created.0,
        [Create::EnumType(CreateEnumType {
            name: declared[0].name.clone(),
            values: declared[0].values.clone()
        })],
        "string→enum ne doit générer ni ajout ni rename de valeur"
    );
    assert!(renamed.0.is_empty() && deleted.0.is_empty());
    assert_eq!(
        changes.modified_columns.len(),
        1,
        "le changement de type doit rester détecté via modified_columns"
    );
}

// ── update_migration_lib ──────────────────────────────────────────────────────

fn tmp_dir(suffix: &str) -> crate::utils::clean_tpm_test::TestTempDir {
    crate::utils::clean_tpm_test::TestTempDir::new("runique_test", suffix)
}

#[test]
fn test_update_migration_lib_creates_lib_file() {
    let path = tmp_dir("create_lib");
    let module = "m20260101000000_create_users_table";

    update_migration_lib(path.as_str(), module).unwrap();

    let content = std::fs::read_to_string(format!("{}/lib.rs", path)).unwrap();
    assert!(content.contains(&format!("mod {};", module)));
    assert!(content.contains(&format!("Box::new({}::Migration)", module)));
    assert!(content.contains("use sea_orm_migration::prelude::*;"));
}

#[test]
fn test_update_migration_lib_appends_to_existing() {
    let path = tmp_dir("append_lib");
    let m1 = "m20260101000000_create_users_table";
    let m2 = "m20260102000000_create_blog_table";

    update_migration_lib(path.as_str(), m1).unwrap();
    update_migration_lib(path.as_str(), m2).unwrap();

    let content = std::fs::read_to_string(format!("{}/lib.rs", path)).unwrap();
    assert!(content.contains(&format!("mod {};", m1)));
    assert!(content.contains(&format!("mod {};", m2)));
}

#[test]
fn test_update_migration_lib_idempotent() {
    let path = tmp_dir("idempotent_lib");
    let module = "m20260101000000_create_users_table";

    update_migration_lib(path.as_str(), module).unwrap();
    update_migration_lib(path.as_str(), module).unwrap();

    let content = std::fs::read_to_string(format!("{}/lib.rs", path)).unwrap();
    let count = content.matches(&format!("mod {};", module)).count();
    assert_eq!(count, 1, "Le module ne doit apparaitre qu'une fois");
}

// Written from cargo-mutants survivors (2026-10-08).

/// `unique` and `default now` each trigger a column change on their own.
#[test]
fn test_diff_detects_unique_or_default_now_alone() {
    let base = schema("blog", "id", vec![col("created", "DateTime")]);
    let with = |f: fn(&mut ParsedColumn)| {
        let mut s = base.clone();
        f(&mut s.columns[0]);
        s
    };
    let unique = with(|c| c.unique = true);
    let default_now = with(|c| c.has_default_now = true);
    assert_eq!(diff_schemas(&base, &unique).modified_columns.len(), 1);
    assert_eq!(diff_schemas(&base, &default_now).modified_columns.len(), 1);
    assert!(
        diff_schemas(&base, &base.clone())
            .modified_columns
            .is_empty()
    );
}

/// An index gone from the model is dropped; one still there is not.
#[test]
fn test_diff_drops_only_the_removed_index() {
    use runique_cli::migration::types::ParsedIndex;
    let idx = |name: &str| ParsedIndex {
        name: name.to_string(),
        columns: vec!["title".to_string()],
        unique: false,
    };
    let mut prev = schema("blog", "id", vec![col("title", "String")]);
    prev.indexes = vec![idx("idx_keep"), idx("idx_gone")];
    let mut curr = prev.clone();
    curr.indexes = vec![idx("idx_keep")];
    let changes = diff_schemas(&prev, &curr);
    let dropped: Vec<&str> = changes
        .dropped_indexes
        .iter()
        .map(|i| i.name.as_str())
        .collect();
    assert_eq!(dropped, ["idx_gone"]);
    assert!(changes.added_indexes.is_empty());
}
