//! Tests : the files `makemigrations` writes and the changes it calls destructive
//! Couvre : seaorm_alter_module_name, seaorm_alter_file_path,
//!          parse_create_file,
//!          destructive_items

use std::fs;

use runique_cli::migration::{seaorm_alter_file_path, seaorm_alter_module_name};

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn temp_dir(suffix: &str) -> crate::utils::clean_tpm_test::TestTempDir {
    crate::utils::clean_tpm_test::TestTempDir::new("runique_test_mig", suffix)
}

// ═══════════════════════════════════════════════════════════════
// seaorm_alter_module_name
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_alter_module_name_format() {
    let name = seaorm_alter_module_name("20260228_120000", "users");
    assert_eq!(name, "m20260228_120000_alter_users_table");
}

#[test]
fn test_alter_module_name_different_tables() {
    assert_eq!(
        seaorm_alter_module_name("20260101_000000", "posts"),
        "m20260101_000000_alter_posts_table"
    );
    assert_eq!(
        seaorm_alter_module_name("20260101_000000", "user_profiles"),
        "m20260101_000000_alter_user_profiles_table"
    );
}

// ═══════════════════════════════════════════════════════════════
// seaorm_alter_file_path
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_alter_file_path_format() {
    let path = seaorm_alter_file_path("/migrations", "20260228_120000", "users");
    assert_eq!(path, "/migrations/m20260228_120000_alter_users_table.rs");
}

#[test]
fn test_alter_file_path_contient_timestamp() {
    let path = seaorm_alter_file_path("/some/path", "20260101_120000", "products");
    assert!(path.contains("20260101_120000"));
    assert!(path.contains("products"));
    assert!(path.ends_with(".rs"));
}

// ═══════════════════════════════════════════════════════════════
// parse_create_file
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_parse_create_file_fichier_inexistant_retourne_err() {
    use runique_cli::migration::parse_create_file;
    let result = parse_create_file("/chemin/inexistant/fichier.rs");
    assert!(result.is_err());
}

#[test]
fn test_parse_create_file_contenu_invalide_retourne_err() {
    use runique_cli::migration::parse_create_file;
    let dir = temp_dir("parse_invalid");
    let file_path = dir.join("invalid.rs");
    fs::write(&file_path, "ce n'est pas du rust valide !!!@@@").unwrap();
    let result = parse_create_file(file_path.to_str().unwrap());
    assert!(result.is_err());
}

// ═══════════════════════════════════════════════════════════════
// scan_entities
// ═══════════════════════════════════════════════════════════════

use runique_cli::migration::scan_entities;

fn entity_user() -> &'static str {
    r#"
    use runique::prelude::*;
    model! {
        User,
        table: "users",
        pk: id => i32,
        {
            username: text [required, unique],
            email: email [required, unique],
            is_active: bool [nullable, default: true],
            created_at: datetime [auto_now],
        }
    }
    "#
}

fn entity_post() -> &'static str {
    r#"
    use runique::prelude::*;
    model! {
        Post,
        table: "posts",
        pk: id => i64,
        {
            title: text [required],
            body: textarea [nullable],
            user_id: int [required],
            published_at: datetime [nullable],
        }
    }
    "#
}

fn entity_product() -> &'static str {
    r#"
    use runique::prelude::*;
    model! {
        Product,
        table: "products",
        pk: id => i32,
        {
            name: text [required],
            price: float [required],
            stock: int [required],
            sku: text [required, unique],
            description: textarea [nullable],
        }
    }
    "#
}

#[test]
fn test_scan_entities_dir_vide_retourne_vide() {
    let dir = temp_dir("scan_empty");
    let result = scan_entities(dir.to_str().unwrap());
    assert!(result.is_ok());
    assert!(result.unwrap().is_empty(), "dossier vide → aucun schéma");
}

#[test]
fn test_scan_entities_dir_inexistant_retourne_err() {
    let result = scan_entities("/chemin/qui/nexiste/pas/du/tout");
    assert!(result.is_err(), "dossier inexistant doit retourner Err");
}

#[test]
fn test_scan_entities_un_fichier() {
    let dir = temp_dir("scan_one");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    assert_eq!(schemas.len(), 1);
    assert_eq!(schemas[0].table_name, "users");
}

#[test]
fn test_scan_entities_deux_fichiers() {
    let dir = temp_dir("scan_two");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    fs::write(dir.join("post.rs"), entity_post()).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    assert_eq!(schemas.len(), 2);
    let tables: Vec<&str> = schemas.iter().map(|s| s.table_name.as_str()).collect();
    assert!(tables.contains(&"users"));
    assert!(tables.contains(&"posts"));
}

#[test]
fn test_scan_entities_trois_fichiers() {
    let dir = temp_dir("scan_three");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    fs::write(dir.join("post.rs"), entity_post()).unwrap();
    fs::write(dir.join("product.rs"), entity_product()).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    assert_eq!(schemas.len(), 3);
}

#[test]
fn test_scan_entities_ignore_mod_rs() {
    let dir = temp_dir("scan_mod");
    fs::write(dir.join("mod.rs"), entity_user()).unwrap();
    fs::write(dir.join("post.rs"), entity_post()).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    assert_eq!(schemas.len(), 1, "mod.rs doit être ignoré");
    assert_eq!(schemas[0].table_name, "posts");
}

#[test]
fn test_scan_entities_ignore_fichiers_non_rs() {
    let dir = temp_dir("scan_nonrs");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    fs::write(dir.join("README.md"), "## Entities").unwrap();
    fs::write(dir.join("schema.toml"), "[table]\nname=\"x\"").unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    assert_eq!(schemas.len(), 1, "seuls les .rs doivent être scannés");
}

#[test]
fn test_scan_entities_fichier_sans_model_macro() {
    let dir = temp_dir("scan_no_macro");
    let src = r#"pub struct Foo { pub id: i32, pub name: String }"#;
    fs::write(dir.join("foo.rs"), src).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    assert!(
        schemas.is_empty(),
        "fichier sans model! ne doit pas générer de schéma"
    );
}

#[test]
fn test_scan_entities_contenu_schema_user() {
    let dir = temp_dir("scan_content_user");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    let s = &schemas[0];
    assert_eq!(s.table_name, "users");
    assert!(s.primary_key.is_some());
    assert_eq!(s.primary_key.as_ref().unwrap().name, "id");
    // 4 champs: username, email, is_active, created_at
    assert_eq!(s.columns.len(), 4);
}

#[test]
fn test_scan_entities_auto_now_est_ignore() {
    let dir = temp_dir("scan_auto_now");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    let created_at = schemas[0]
        .columns
        .iter()
        .find(|c| c.name == "created_at")
        .unwrap();
    assert!(
        !created_at.ignored,
        "created_at (auto_now) ne doit PAS être ignored"
    );
}

#[test]
fn test_scan_entities_champs_unique_detectes() {
    let dir = temp_dir("scan_unique");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    let username = schemas[0]
        .columns
        .iter()
        .find(|c| c.name == "username")
        .unwrap();
    assert!(username.unique, "username doit être unique");
}

#[test]
fn test_scan_entities_melange_valide_invalide() {
    let dir = temp_dir("scan_mixed");
    fs::write(dir.join("user.rs"), entity_user()).unwrap();
    fs::write(dir.join("garbage.rs"), "let x = !!@@;").unwrap();
    let err = scan_entities(dir.to_str().unwrap())
        .expect_err("un fichier illisible arrête le scan au lieu d'être ignoré");
    assert!(
        format!("{err:#}").contains("garbage.rs"),
        "l'erreur nomme le fichier : {err:#}"
    );
}

#[test]
fn test_scan_entities_modele_invalide_est_une_erreur() {
    let dir = temp_dir("scan_bad_model");
    fs::write(
        dir.join("post.rs"),
        r#"model! { Post, table: "posts", pk: id => i32, { title: texte [required] } }"#,
    )
    .unwrap();
    let err = scan_entities(dir.to_str().unwrap()).expect_err("type inconnu refusé");
    let msg = format!("{err:#}");
    assert!(msg.contains("post.rs") && msg.contains("texte"), "{msg}");
}

#[test]
fn test_scan_entities_belongs_to_vise_la_vraie_table_et_pk() {
    let dir = temp_dir("scan_belongs_to");
    fs::write(
        dir.join("shelf.rs"),
        r#"model! { Shelf, table: "library_shelves", pk: code => i32, { label: text [required] } }"#,
    )
    .unwrap();
    fs::write(
        dir.join("book.rs"),
        r#"model! { Book, table: "library_books", pk: id => i32, { shelf_code: int [required] },
            relations: { belongs_to: shelf via shelf_code [cascade] } }"#,
    )
    .unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    let book = schemas
        .iter()
        .find(|s| s.table_name == "library_books")
        .unwrap();
    let fk = &book.foreign_keys[0];
    assert_eq!(fk.to_table, "library_shelves");
    assert_eq!(fk.to_column, "code");
    assert_eq!(fk.on_delete, runique_cli::migration::FkAction::Cascade);
}

#[test]
fn test_scan_entities_belongs_to_cible_inconnue_est_une_erreur() {
    let dir = temp_dir("scan_belongs_to_unknown");
    fs::write(
        dir.join("book.rs"),
        r#"model! { Book, table: "library_books", pk: id => i32, { shelf_code: int [required] },
            relations: { belongs_to: shelf via shelf_code [no_action] } }"#,
    )
    .unwrap();
    let err = scan_entities(dir.to_str().unwrap()).expect_err("cible introuvable");
    assert!(format!("{err:#}").contains("shelf"), "{err:#}");
}

#[test]
fn test_scan_entities_belongs_to_table_framework() {
    let dir = temp_dir("scan_belongs_to_framework");
    fs::write(
        dir.join("note.rs"),
        r#"model! { Note, table: "notes", pk: id => i32, { author_id: int [required] },
            relations: { belongs_to: eihwaz_users via author_id [cascade] } }"#,
    )
    .unwrap();
    let schemas = scan_entities(dir.to_str().unwrap()).unwrap();
    let fk = &schemas[0].foreign_keys[0];
    assert_eq!(
        (fk.to_table.as_str(), fk.to_column.as_str()),
        ("eihwaz_users", "id")
    );
}

// ═══════════════════════════════════════════════════════════════
// destructive_items
// ═══════════════════════════════════════════════════════════════

use runique_cli::migration::{
    Create, CreateAnswer, CreateKey, Delete, DeleteAnswer, DeleteColumn, DeleteKey, Order,
    RenameAnswer, Update, UpdateAnswer, UpdateColumn, destructive_items,
    types::{ParsedColumn, ParsedFk},
};

fn col(name: &str, col_type: &str, nullable: bool) -> ParsedColumn {
    ParsedColumn {
        name: name.to_string(),
        col_type: runique_cli::migration::ColumnType::from_name(col_type)
            .expect("the name of a column type"),
        nullable,
        ..Default::default()
    }
}

fn col_enum(name: &str, enum_name: &str, values: &[&str]) -> ParsedColumn {
    ParsedColumn {
        enum_name: Some(enum_name.to_string()),
        enum_string_values: values.iter().map(|s| s.to_string()).collect(),
        ..col(name, "String", false)
    }
}

/// The destructive elements of what the variants answered, each as the line
/// shown to the developer.
fn lines(create: Vec<Create>, update: Vec<Update>, delete: Vec<Delete>) -> Vec<String> {
    let create = CreateAnswer(create.into_iter().map(|c| (Order::CreateKeys, c)).collect());
    let update = UpdateAnswer(
        update
            .into_iter()
            .map(|c| (Order::ModifyColumns, c))
            .collect(),
    );
    let delete = DeleteAnswer(
        delete
            .into_iter()
            .map(|c| (Order::DeleteColumns, c))
            .collect(),
    );
    destructive_items(&create, &RenameAnswer::default(), &update, &delete)
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn dropped(table: &str, column: ParsedColumn) -> Delete {
    Delete::Column(DeleteColumn {
        table: table.to_string(),
        column,
    })
}

fn redefined(table: &str, from: ParsedColumn, to: ParsedColumn) -> Update {
    Update::Column(UpdateColumn {
        table: table.to_string(),
        name: to.name.clone(),
        from,
        to,
    })
}

#[test]
fn no_changes_returns_empty() {
    assert!(lines(vec![], vec![], vec![]).is_empty());
}

#[test]
fn dropped_column_detected() {
    let msgs = lines(
        vec![],
        vec![],
        vec![dropped("users", col("email", "Text", true))],
    );
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].contains("users.email"));
    assert!(msgs[0].contains("DROP COLUMN"));
}

#[test]
fn type_change_detected() {
    let msgs = lines(
        vec![],
        vec![redefined(
            "posts",
            col("views", "Integer", false),
            col("views", "BigInteger", false),
        )],
        vec![],
    );
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].contains("posts.views"));
    assert!(
        msgs[0].contains("type Integer -> BigInteger"),
        "{}",
        msgs[0]
    );
}

#[test]
fn string_to_enum_requires_force() {
    // Bug J (2026-09-01) : `col_type` reste "String" des deux côtés pour un
    // enum — sans le check dédié, ce changement passerait sans jamais demander
    // `--force`, alors que la migration générée nécessite une intervention
    // manuelle (cf. `diff.rs`/`generators.rs`).
    let msgs = lines(
        vec![],
        vec![redefined(
            "cour_block",
            col("block_type", "String", false),
            col_enum("block_type", "CourBlockType", &["text", "code"]),
        )],
        vec![],
    );
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].contains("cour_block.block_type"));
    assert!(msgs[0].contains("enum"));
}

#[test]
fn nullable_to_required_detected() {
    let msgs = lines(
        vec![],
        vec![redefined(
            "orders",
            col("note", "Text", true),
            col("note", "Text", false),
        )],
        vec![],
    );
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].contains("orders.note"));
    assert!(msgs[0].contains("not_null"));
}

#[test]
fn same_type_nullable_to_nullable_not_destructive() {
    let update = redefined(
        "items",
        col("desc", "Text", true),
        col("desc", "Text", true),
    );
    assert!(lines(vec![], vec![update], vec![]).is_empty());
}

#[test]
fn multiple_tables_all_collected() {
    let msgs = lines(
        vec![],
        vec![redefined(
            "orders",
            col("amount", "Integer", false),
            col("amount", "BigInteger", false),
        )],
        vec![dropped("users", col("phone", "Text", true))],
    );
    assert_eq!(msgs.len(), 2);
    assert!(msgs.iter().any(|m| m.contains("users.phone")));
    assert!(msgs.iter().any(|m| m.contains("orders.amount")));
}

// ── FK tests ──────────────────────────────────────────────────────────────────

fn fk(from: &str, to_table: &str, on_delete: runique_cli::migration::FkAction) -> ParsedFk {
    ParsedFk {
        from_column: from.to_string(),
        to_table: to_table.to_string(),
        to_column: "id".to_string(),
        more_columns: Vec::new(),
        on_delete,
        on_update: runique_cli::migration::FkAction::NoAction,
        name: None,
    }
}

/// A key added to the existing table `table`.
fn added(table: &str, key: ParsedFk) -> Vec<String> {
    lines(
        vec![Create::Key(CreateKey {
            table: table.to_string(),
            key,
        })],
        vec![],
        vec![],
    )
}

#[test]
fn dropped_fk_detected() {
    let msgs = lines(
        vec![],
        vec![],
        vec![Delete::Key(DeleteKey {
            table: "comments".to_string(),
            key: fk(
                "post_id",
                "posts",
                runique_cli::migration::FkAction::Restrict,
            ),
            named_for: "comments".to_string(),
            target_at_run: "posts".to_string(),
        })],
    );
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].contains("comments.post_id"));
    assert!(msgs[0].contains("DROP FOREIGN KEY"));
    assert!(msgs[0].contains("posts"));
}

#[test]
fn added_fk_cascade_detected() {
    let msgs = added(
        "orders",
        fk(
            "user_id",
            "users",
            runique_cli::migration::FkAction::Cascade,
        ),
    );
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].contains("orders.user_id"));
    assert!(msgs[0].contains("CASCADE"));
}

#[test]
fn added_fk_restrict_not_destructive() {
    let key = fk(
        "user_id",
        "users",
        runique_cli::migration::FkAction::Restrict,
    );
    assert!(added("orders", key).is_empty());
}

#[test]
fn added_fk_set_null_not_destructive() {
    let key = fk(
        "user_id",
        "users",
        runique_cli::migration::FkAction::SetNull,
    );
    assert!(added("orders", key).is_empty());
}

#[test]
fn added_fk_no_action_not_destructive() {
    let key = fk(
        "category_id",
        "categories",
        runique_cli::migration::FkAction::NoAction,
    );
    assert!(added("items", key).is_empty());
}

// ═══════════════════════════════════════════════════════════════
// seaorm_extend_module_name / seaorm_extend_file_path
// ═══════════════════════════════════════════════════════════════

use runique_cli::migration::{seaorm_extend_file_path, seaorm_extend_module_name};

#[test]
fn extend_module_name_format() {
    let name = seaorm_extend_module_name("20260101_000000", "eihwaz_users");
    assert_eq!(name, "m20260101_000000_extend_eihwaz_users_table");
}

#[test]
fn extend_module_name_tables_differentes() {
    assert_eq!(
        seaorm_extend_module_name("20260101_000000", "posts"),
        "m20260101_000000_extend_posts_table"
    );
}

#[test]
fn extend_file_path_format() {
    let path = seaorm_extend_file_path("/migrations", "20260101_000000", "eihwaz_users");
    assert_eq!(
        path,
        "/migrations/m20260101_000000_extend_eihwaz_users_table.rs"
    );
}

#[test]
fn extend_file_path_termine_par_rs() {
    let path = seaorm_extend_file_path("/some/path", "20260228_120000", "orders");
    assert!(path.ends_with(".rs"));
    assert!(path.contains("orders"));
}

// ═══════════════════════════════════════════════════════════════
// merge_extend_schemas
// ═══════════════════════════════════════════════════════════════

use runique_cli::migration::{merge_extend_schemas, types::ParsedSchema};

fn extend_schema(table: &str, col_names: &[&str]) -> ParsedSchema {
    ParsedSchema {
        table_name: table.to_string(),
        primary_key: None,
        key_columns: vec![],
        columns: col_names
            .iter()
            .map(|n| ParsedColumn {
                name: n.to_string(),
                col_type: runique_cli::migration::ColumnType::Text,
                ..Default::default()
            })
            .collect(),
        foreign_keys: vec![],
        indexes: vec![],
        extensions: vec![],
    }
}

#[test]
fn merge_meme_table_concatene_colonnes() {
    let s1 = extend_schema("eihwaz_users", &["bio"]);
    let s2 = extend_schema("eihwaz_users", &["telephone"]);
    let result = merge_extend_schemas(vec![s1, s2]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].table_name, "eihwaz_users");
    assert_eq!(result[0].columns.len(), 2);
    let names: Vec<&str> = result[0].columns.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"bio"));
    assert!(names.contains(&"telephone"));
}

#[test]
fn merge_tables_differentes_reste_separees() {
    let s1 = extend_schema("eihwaz_users", &["bio"]);
    let s2 = extend_schema("orders", &["note"]);
    let result = merge_extend_schemas(vec![s1, s2]);
    assert_eq!(result.len(), 2);
}

#[test]
fn merge_ordre_premiere_occurrence_preserve() {
    let s1 = extend_schema("table_a", &["col1"]);
    let s2 = extend_schema("table_b", &["col2"]);
    let s3 = extend_schema("table_a", &["col3"]);
    let result = merge_extend_schemas(vec![s1, s2, s3]);
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].table_name, "table_a");
    assert_eq!(result[1].table_name, "table_b");
    assert_eq!(result[0].columns.len(), 2);
}

#[test]
fn merge_vide_retourne_vide() {
    let result = merge_extend_schemas(vec![]);
    assert!(result.is_empty());
}

// ═══════════════════════════════════════════════════════════════
// scan_extend_blocks
// ═══════════════════════════════════════════════════════════════

use runique_cli::migration::scan_extend_blocks;

#[test]
fn scan_extend_dir_vide_retourne_vide() {
    let dir = temp_dir("scan_ext_empty");
    let result = scan_extend_blocks(dir.to_str().unwrap());
    assert!(result.is_ok());
    assert!(result.unwrap().is_empty());
}

#[test]
fn scan_extend_dir_inexistant_retourne_err() {
    let result = scan_extend_blocks("/chemin/qui/nexiste/pas");
    assert!(result.is_err());
}

#[test]
fn scan_extend_detecte_un_bloc() {
    let dir = temp_dir("scan_ext_one");
    let src = r#"
        extend! {
            table: "eihwaz_users",
            fields: { bio: textarea, }
        }
    "#;
    fs::write(dir.join("user_ext.rs"), src).unwrap();
    let result = scan_extend_blocks(dir.to_str().unwrap()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].table_name, "eihwaz_users");
}

#[test]
fn scan_extend_ignore_fichier_sans_extend() {
    let dir = temp_dir("scan_ext_no_macro");
    fs::write(dir.join("user.rs"), "pub struct User { pub id: i32 }").unwrap();
    let result = scan_extend_blocks(dir.to_str().unwrap()).unwrap();
    assert!(result.is_empty());
}

#[test]
fn scan_extend_ignore_mod_rs() {
    let dir = temp_dir("scan_ext_mod");
    let src = r#"extend! { table: "users", fields: { x: text, } }"#;
    fs::write(dir.join("mod.rs"), src).unwrap();
    let result = scan_extend_blocks(dir.to_str().unwrap()).unwrap();
    assert!(result.is_empty());
}
