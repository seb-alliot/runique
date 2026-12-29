//! An enum name declared by more than one model.
use std::fs;

use super::{
    super::*,
    test_engines::{TestEngine, run_on},
    waiting_replaced::{USERS, everything, generated, project},
};
use crate::atomic::tests::TempDir;

const ORDERS: &str = r#"model! { Order, table: "commandes", pk: id => i32, enums: { Statut: [Attente, Payee] },
    { reference: text [required], statut: choice [enum(Statut), required] } }"#;
const INVOICES: &str = r#"model! { Invoice, table: "factures", pk: id => i32, enums: { Statut: [Brouillon, Emise] },
    { numero: text [required], statut: choice [enum(Statut), required] } }"#;

/// What reading the models of `files` (file name, content) answers.
pub(super) fn scanned(files: &[(&str, &str)]) -> Result<Vec<String>, String> {
    let dir = TempDir::new();
    let (entities, _) = project(&dir);
    for (name, content) in files {
        fs::write(format!("{entities}/{name}"), content).unwrap();
    }
    scan_models(&entities)
        .map(|found| found.schemas.into_iter().map(|s| s.table_name).collect())
        .map_err(|e| e.to_string())
}

// Two models, one enum name: refused, naming the enum and both tables,
// whether the values differ or not.
#[test]
fn an_enum_declared_by_two_models_is_refused() {
    let error = scanned(&[("order.rs", ORDERS), ("invoice.rs", INVOICES)]).unwrap_err();
    assert!(error.contains("  Statut: commandes, factures"), "{error}");

    let same_values = INVOICES.replace("[Brouillon, Emise]", "[Attente, Payee]");
    let error = scanned(&[("order.rs", ORDERS), ("invoice.rs", &same_values)]).unwrap_err();
    assert!(error.contains("  Statut: commandes, factures"), "{error}");
}

// The same `as "Name"` and the same values: one type, which both tables use.
// Other values, and it is refused like any name declared twice.
#[test]
fn two_models_share_an_enum_they_name_and_fill_alike() {
    let shared = |model: &str| {
        model
            .replace("Statut: [", "Statut as \"OrderStatus\": [")
            .replace("[Brouillon, Emise]", "[Attente, Payee]")
    };
    let (orders, invoices) = (shared(ORDERS), shared(INVOICES));
    assert_eq!(
        scanned(&[("order.rs", &orders), ("invoice.rs", &invoices)]).unwrap(),
        ["factures", "commandes"]
    );

    let other = invoices.replace("[Attente, Payee]", "[Payee, Attente]");
    let error = scanned(&[("order.rs", &orders), ("invoice.rs", &other)]).unwrap_err();
    assert!(
        error.contains("  OrderStatus: commandes, factures"),
        "{error}"
    );
}

// A shared enum has one file, named in lowercase, and its type keeps the
// name it was given.
fn a_shared_enum_is_created_once_under_its_given_name(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    for (file, model) in [("order.rs", ORDERS), ("invoice.rs", INVOICES)] {
        let model = model
            .replace("Statut: [", "Statut as \"OrderStatus\": [")
            .replace("[Brouillon, Emise]", "[Attente, Payee]");
        fs::write(format!("{entities}/{file}"), model).unwrap();
    }
    run_on(&entities, &path, false, engine).unwrap();

    let modules = lib_modules(&path).unwrap();
    let created: Vec<&String> = modules
        .iter()
        .filter(|module| module.ends_with("_enum"))
        .collect();
    assert_eq!(created.len(), 1, "{modules:?}");
    assert!(
        created[0].ends_with("_create_orderstatus_enum"),
        "{modules:?}"
    );
    if let DatabaseEngine::PostgreSQL = engine.engine {
        let content = fs::read_to_string(format!("{path}/{}.rs", created[0])).unwrap();
        assert!(content.contains(r#""\"OrderStatus\"""#), "{content}");
    }
    // Asked again, nothing is left to do.
    let before = lib_modules(&path).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(lib_modules(&path).unwrap(), before);
}
on_every_engine!(a_shared_enum_is_created_once_under_its_given_name);

// The other side: each model its own name, and both are read.
#[test]
fn two_models_with_their_own_enum_names_are_read() {
    let renamed = INVOICES.replace("Statut", "StatutFacture");
    assert_eq!(
        scanned(&[("order.rs", ORDERS), ("invoice.rs", &renamed)]).unwrap(),
        ["factures", "commandes"]
    );
}

// One declaration used by several fields of its model, a list field
// included, is still one declaration.
#[test]
fn several_fields_of_a_model_share_its_enum() {
    let model = r#"model! { Order, table: "commandes", pk: id => i32, enums: { Statut: [Attente, Payee] },
        { statut: choice [enum(Statut), required], ancien: choice [enum(Statut), nullable],
          etapes: checkbox [enum(Statut)] } }"#;
    assert_eq!(
        scanned(&[("order.rs", model)]).unwrap(),
        ["commandes", "commandes_etapes"]
    );
}

// Every name declared twice is listed at once, sorted; a name declared once
// is not.
#[test]
fn every_enum_declared_twice_is_named_at_once() {
    let orders = r#"model! { Order, table: "commandes", pk: id => i32,
        enums: { Statut: [Attente, Payee], Canal: [Web, Boutique], Devise: [Eur, Usd] },
        { statut: choice [enum(Statut), required], canal: choice [enum(Canal), required],
          devise: choice [enum(Devise), required] } }"#;
    let invoices = r#"model! { Invoice, table: "factures", pk: id => i32,
        enums: { Statut: [Brouillon, Emise], Canal: [Web, Courrier] },
        { statut: choice [enum(Statut), required], canal: choice [enum(Canal), required] } }"#;

    let error = scanned(&[("order.rs", orders), ("invoice.rs", invoices)]).unwrap_err();

    let canal = error.find("  Canal: commandes, factures").expect(&error);
    let statut = error.find("  Statut: commandes, factures").expect(&error);
    assert!(canal < statut, "{error}");
    assert!(!error.contains("Devise"), "{error}");
}

// An enum stored as an integer is no type of the database: two models may
// each have one of the same name.
#[test]
fn an_integer_enum_is_not_a_database_type_and_may_be_declared_twice() {
    let orders = r#"model! { Order, table: "commandes", pk: id => i32, enums: { Priorite: i16 [Basse = 0, Haute = 1] },
        { priorite: choice [enum(Priorite), required] } }"#;
    let invoices = orders
        .replace("Order", "Invoice")
        .replace("commandes", "factures");
    assert_eq!(
        scanned(&[("order.rs", orders), ("invoice.rs", &invoices)]).unwrap(),
        ["factures", "commandes"]
    );
}

// A block extending a framework table declares its enums like a model.
#[test]
fn an_enum_of_an_extend_block_counts_as_a_declaration() {
    const BLOCK: &str = r#"extend! { table: "eihwaz_users", enums: { Statut: [Actif, Inactif] },
        fields: { statut: choice [enum(Statut), nullable] } }"#;

    let error = scanned(&[("order.rs", ORDERS), ("profile.rs", BLOCK)]).unwrap_err();
    assert!(
        error.contains("  Statut: commandes, extend!{} eihwaz_users"),
        "{error}"
    );

    let renamed = BLOCK.replace("Statut", "StatutCompte");
    assert_eq!(
        scanned(&[("order.rs", ORDERS), ("profile.rs", &renamed)]).unwrap(),
        ["commandes"]
    );
}

// A paused model is out of everything the command does, this check included.
#[test]
fn a_paused_model_is_out_of_the_enum_check() {
    let paused = INVOICES.replace(
        "statut: choice [enum(Statut), required] }",
        "statut: choice [enum(Statut), required] }, meta: { managed: false }",
    );
    assert_ne!(paused, INVOICES);
    assert_eq!(
        scanned(&[("order.rs", ORDERS), ("invoice.rs", &paused)]).unwrap(),
        ["commandes"]
    );
}

// The whole command: refused with or without `--force`, nothing written,
// not even the table of the model that is right.
fn the_command_writes_nothing_when_an_enum_is_declared_twice(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    fs::write(format!("{entities}/order.rs"), ORDERS).unwrap();
    fs::write(format!("{entities}/invoice.rs"), INVOICES).unwrap();
    let before = everything(&dir);

    for force in [false, true] {
        let error = run_on(&entities, &path, force, engine)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            tf(
                runique_i18n::keys::cli::makemigrations::error::ENUM_DECLARED_TWICE,
                &["  Statut: commandes, factures"]
            ),
            "force: {force}"
        );
        assert_eq!(everything(&dir), before, "force: {force}");
    }

    // One of the two renamed: the three tables are migrated.
    fs::write(
        format!("{entities}/invoice.rs"),
        INVOICES.replace("Statut", "StatutFacture"),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 3);
}
on_every_engine!(the_command_writes_nothing_when_an_enum_is_declared_twice);
