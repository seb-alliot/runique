//! Tests : macros/context/context_builder.rs
//! Couvre : ContextBuilder::new, add, update, Deref, DerefMut

use runique::macros::context::context_builder::ContextBuilder;
use serde_json::json;

// ═══════════════════════════════════════════════════════════════
// Création
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_context_helper_new_est_vide() {
    let ctx = ContextBuilder::new();
    // Un contexte vide doit pouvoir être créé sans paniquer
    let _ = ctx;
}

#[test]
fn test_context_helper_default_identique_a_new() {
    let a = ContextBuilder::new();
    let b = ContextBuilder::default();
    // Les deux doivent produire des contextes fonctionnels
    let _ = (a, b);
}

// ═══════════════════════════════════════════════════════════════
// add
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_add_string() {
    let ctx = ContextBuilder::new().add("username", "alice");
    // Le contexte doit contenir la clé après sérialisation
    let _ = ctx;
}

#[test]
fn test_add_number() {
    let _ctx = ContextBuilder::new().add("count", 42u32);
}

#[test]
fn test_add_bool() {
    let _ctx = ContextBuilder::new().add("is_admin", true);
}

#[test]
fn test_add_chaining() {
    let _ctx = ContextBuilder::new()
        .add("a", "valeur_a")
        .add("b", 123i32)
        .add("c", false);
}

// ═══════════════════════════════════════════════════════════════
// update
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_update_avec_objet_json() {
    let data = json!({ "key1": "value1", "key2": 42 });
    let _ctx = ContextBuilder::new().update(data);
}

#[test]
fn test_update_ignore_non_objet() {
    // Une valeur JSON non-objet (array, string, etc.) ne doit pas paniquer
    let data = json!([1, 2, 3]);
    let _ctx = ContextBuilder::new().update(data);
}

#[test]
fn test_update_objet_vide() {
    let data = json!({});
    let _ctx = ContextBuilder::new().update(data);
}

#[test]
fn test_update_apres_add() {
    let data = json!({ "extra": "info" });
    let _ctx = ContextBuilder::new().add("existing", "value").update(data);
}

// ═══════════════════════════════════════════════════════════════
// Deref / DerefMut
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_deref_permet_acces_aux_methodes_tera_context() {
    // add() consomme self et retourne un nouveau ContextBuilder
    let mut ctx = ContextBuilder::new().add("key", "value");
    // insert directement via DerefMut sur Context
    ctx.insert("autre", &"autre_val");
}

// Written from cargo-mutants survivors (2026-10-07): the tests above build a
// helper but never read it back, so `add`/`update` returning an empty context passed.
#[test]
fn test_add_and_update_land_in_the_context() {
    let mut helper = ContextBuilder::new()
        .add("username", "alice")
        .update(json!({ "count": 3, "admin": true }));
    assert_eq!(
        helper.get("username").map(|v| v.to_string()).as_deref(),
        Some("alice")
    );
    assert!(helper.get("count").is_some() && helper.get("admin").is_some());
    helper.insert("extra", &1);
    let ctx: tera::Context = helper.into();
    assert!(ctx.get("username").is_some() && ctx.get("extra").is_some());
}
