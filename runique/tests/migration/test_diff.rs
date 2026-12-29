//! Tests : Migration Diff
//! Couvre : la comparaison par les variantes, db_columns

use runique_cli::migration::{
    Create, CreateEnumType, CreateEnumValue, CreateFound, Delete, DeleteEnumValue, DeleteFound,
    NameChange, Rename, RenameEnumValue, RenameFound, db_columns, enums_of_schemas, previous_enums,
    types::{EnumPlace, ParsedColumn, ParsedEnum, ParsedSchema},
};

use crate::migration::compare;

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
        key_columns: vec![],
        columns,
        foreign_keys: vec![],
        indexes: vec![],
        ..ParsedSchema::default()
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

// ── Diff::is_empty ────────────────────────────────────────────────────────────

#[test]
fn test_changes_is_empty_when_no_changes() {
    let s = schema("blog", "id", vec![col("title", "String")]);
    let diff = compare(&s, &s);
    assert!(diff.is_empty());
}

#[test]
fn test_changes_not_empty_for_new_table() {
    let s = schema("blog", "id", vec![col("title", "String")]);
    let empty = ParsedSchema {
        table_name: "blog".to_string(),
        primary_key: Some(col("id", "Integer")),
        key_columns: vec![],
        columns: vec![],
        foreign_keys: vec![],
        indexes: vec![],
        ..ParsedSchema::default()
    };
    let diff = compare(&empty, &s);
    assert!(!diff.is_empty());
}

// ── La comparaison d'une table ────────────────────────────────────────────────

#[test]
fn test_diff_no_changes_identical_schemas() {
    let s = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("views", "Integer")],
    );
    let diff = compare(&s, &s);
    assert!(diff.create.columns().is_empty());
    assert!(diff.delete.columns().is_empty());
    assert!(diff.update.0.is_empty());
}

#[test]
fn test_diff_detects_added_column() {
    let prev = schema("blog", "id", vec![col("title", "String")]);
    let curr = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("views", "Integer")],
    );
    let diff = compare(&prev, &curr);
    assert_eq!(diff.create.columns().len(), 1);
    assert_eq!(diff.create.columns()[0].column.name, "views");
}

#[test]
fn test_diff_detects_dropped_column() {
    let prev = schema(
        "blog",
        "id",
        vec![col("title", "String"), col("views", "Integer")],
    );
    let curr = schema("blog", "id", vec![col("title", "String")]);
    let diff = compare(&prev, &curr);
    assert_eq!(diff.delete.columns().len(), 1);
    assert_eq!(diff.delete.columns()[0].column.name, "views");
}

#[test]
fn test_diff_detects_type_change() {
    let prev = schema("blog", "id", vec![col("views", "Integer")]);
    let curr = schema("blog", "id", vec![col("views", "BigInteger")]);
    let diff = compare(&prev, &curr);
    assert_eq!(diff.update.0.len(), 1);
    let updated = diff.update.columns().remove(0);
    let (old, new) = (&updated.from, &updated.to);
    assert_eq!(old.col_type, "Integer");
    assert_eq!(new.col_type, "BigInteger");
}

#[test]
fn test_diff_detects_nullable_change() {
    let prev = schema("blog", "id", vec![col("summary", "String")]);
    let curr = schema("blog", "id", vec![col_nullable("summary", "String")]);
    let diff = compare(&prev, &curr);
    assert_eq!(diff.update.0.len(), 1);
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
    let diff = compare(&prev, &curr);
    assert_eq!(diff.create.columns().len(), 1, "new_field ajouté");
    assert_eq!(diff.delete.columns().len(), 1, "old_field supprimé");
    assert!(!diff.is_empty());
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
    let deleted = DeleteFound::collect_enums(previous, current, &renamed, &[]);
    (renamed, created, deleted)
}

fn col_enum(name: &str, enum_name: &str, values: &[&str]) -> ParsedColumn {
    ParsedColumn {
        enum_name: Some(enum_name.to_string()),
        enum_string_values: values.iter().map(|s| s.to_string()).collect(),
        ..col(name, "String")
    }
}

/// Une colonne enum dont les valeurs déclarent `changed_from` : `(avant, après)`.
fn col_enum_changed(
    name: &str,
    enum_name: &str,
    values: &[&str],
    changes: &[(&str, &str)],
) -> ParsedColumn {
    ParsedColumn {
        enum_changes: changes
            .iter()
            .map(|(from, to)| NameChange {
                from: from.to_string(),
                to: to.to_string(),
            })
            .collect(),
        ..col_enum(name, enum_name, values)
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
        vec![col_enum_changed(
            "status",
            "Status",
            &["Ajouté", "Fix"],
            &[("Ajoute", "Ajouté")],
        )],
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
    assert!(compare(&prev, &curr).is_empty());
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
        vec![col_enum_changed(
            "status",
            "Status",
            &["V1", "V2", "v3"],
            &[("v1", "V1"), ("v2", "V2")],
        )],
    );
    let (renamed, _, _) = found(&[enum_of(&prev)], &[enum_of(&curr)]);
    assert_eq!(renamed.0.len(), 2);
}

#[test]
fn test_diff_enum_valeur_changee_sans_declaration_pas_de_rename() {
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
    assert!(renamed.0.is_empty(), "{renamed:?}");
    assert_eq!(
        created.0,
        [Create::EnumValue(CreateEnumValue {
            enum_name: "status".to_string(),
            value: "Ajouté".to_string(),
            former_values: vec!["Ajoute".to_string(), "Fix".to_string()],
            places: vec![EnumPlace {
                table: "articles".to_string(),
                column: "status".to_string(),
            }],
        })]
    );
    assert_eq!(
        deleted.0,
        [Delete::EnumValue(DeleteEnumValue {
            enum_name: "status".to_string(),
            value: "Ajoute".to_string(),
            change_to: None,
            places: vec![EnumPlace {
                table: "articles".to_string(),
                column: "status".to_string(),
            }],
        })]
    );
}

#[test]
fn test_diff_enum_valeur_fusionnee_dit_ou_vont_ses_lignes() {
    let prev = schema(
        "articles",
        "id",
        vec![col_enum("status", "Status", &["Fix", "Added"])],
    );
    let curr = schema(
        "articles",
        "id",
        vec![col_enum_changed(
            "status",
            "Status",
            &["Fix"],
            &[("Added", "Fix")],
        )],
    );
    let (renamed, created, deleted) = found(&[enum_of(&prev)], &[enum_of(&curr)]);
    assert!(renamed.0.is_empty() && created.0.is_empty());
    assert_eq!(
        deleted.0,
        [Delete::EnumValue(DeleteEnumValue {
            enum_name: "status".to_string(),
            value: "Added".to_string(),
            change_to: Some("Fix".to_string()),
            places: vec![EnumPlace {
                table: "articles".to_string(),
                column: "status".to_string(),
            }],
        })]
    );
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
        vec![col_enum_changed(
            "status",
            "Status",
            &["new"],
            &[("old", "new")],
        )],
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
    // changement de type, laissé au chemin générique `modified_columns`.
    let prev = schema("cour_block", "id", vec![col("block_type", "String")]);
    let curr = schema(
        "cour_block",
        "id",
        vec![col_enum("block_type", "CourBlockType", &["text", "code"])],
    );
    let diff = compare(&prev, &curr);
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
        diff.update.0.len(),
        1,
        "le changement de type doit rester détecté via modified_columns"
    );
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
    assert_eq!(compare(&base, &unique).update.0.len(), 1);
    assert_eq!(compare(&base, &default_now).update.0.len(), 1);
    assert!(compare(&base, &base.clone()).update.0.is_empty());
}

/// An index gone from the model is dropped; one still there is not.
#[test]
fn test_diff_drops_only_the_removed_index() {
    use runique_cli::migration::types::ParsedIndex;
    let idx = |name: &str| ParsedIndex {
        name: name.to_string(),
        columns: vec!["title".to_string()],
        unique: false,
        ..ParsedIndex::default()
    };
    let mut prev = schema("blog", "id", vec![col("title", "String")]);
    prev.indexes = vec![idx("idx_keep"), idx("idx_gone")];
    let mut curr = prev.clone();
    curr.indexes = vec![idx("idx_keep")];
    let diff = compare(&prev, &curr);
    let dropped_indexes = diff.delete.indexes();
    let dropped: Vec<&str> = dropped_indexes
        .iter()
        .map(|i| i.index.name.as_str())
        .collect();
    assert_eq!(dropped, ["idx_gone"]);
    assert!(diff.create.indexes().is_empty());
}
