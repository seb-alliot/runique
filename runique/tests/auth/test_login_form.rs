//! Tests : auth/user/forms.rs + forms/traits/runique_form.rs (méthodes par défaut)
//!
//! Couvre :
//! - LoginAdmin::register_fields, from_form, forms, forms_mut
//!   (et les méthodes générées par impl_form_access! dans macros/forms/impl_form.rs)
//! - build_form_for_test, clean_field, clean, is_valid

use std::{collections::HashMap, sync::Arc};

use axum::http::Method;
use runique::{
    auth::LoginAdmin,
    forms::{
        form::Forms,
        traits::runique_form::{FormAccess, RuniqueForm, build_form_for_test},
    },
};
use tera::Tera;

// ── Helper ────────────────────────────────────────────────────────────────────

fn make_tera() -> Arc<Tera> {
    Arc::new(Tera::default())
}

fn login_form() -> LoginAdmin {
    let mut form = Forms::new("csrf_token");
    LoginAdmin::register_fields(&mut form);
    LoginAdmin::from_form(form)
}

// ═══════════════════════════════════════════════════════════════
// register_fields / from_form
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_register_fields_cree_username_et_password() {
    let mut form = Forms::new("csrf_token");
    LoginAdmin::register_fields(&mut form);
    assert!(form.fields().contains_key("username"));
    assert!(form.fields().contains_key("password"));
}

#[test]
fn test_from_form_conserve_les_champs() {
    let login = login_form();
    assert!(login.form.fields().contains_key("username"));
    assert!(login.form.fields().contains_key("password"));
}

// ═══════════════════════════════════════════════════════════════
// forms / forms_mut  (générés par impl_form_access!)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_get_form_retourne_reference_correcte() {
    let login = login_form();
    let f = login.forms();
    assert!(f.fields().contains_key("username"));
    assert!(f.fields().contains_key("password"));
}

// ═══════════════════════════════════════════════════════════════
// build_form  (forms/traits/runique_form.rs)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_build_cree_formulaire_avec_renderer() {
    let tera = make_tera();
    let form = build_form_for_test::<LoginAdmin>(tera, "token_csrf", "login");
    assert!(form.forms().fields().contains_key("username"));
    assert!(form.forms().fields().contains_key("password"));
}

#[test]
fn test_build_csrf_token_enregistre() {
    let tera = make_tera();
    let form = build_form_for_test::<LoginAdmin>(tera, "mon_token", "login");
    assert_eq!(form.forms().session_csrf_token, "mon_token");
}

// ═══════════════════════════════════════════════════════════════
// RuniqueForm::clean_field  (forms/traits/runique_form.rs — impl par défaut)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_clean_field_champ_existant_retourne_vrai() {
    let mut login = login_form();
    assert!(login.clean_field("username").await);
}

#[tokio::test]
async fn test_clean_field_champ_password_existant_retourne_vrai() {
    let mut login = login_form();
    assert!(login.clean_field("password").await);
}

#[tokio::test]
async fn test_clean_field_champ_inexistant_retourne_faux() {
    let mut login = login_form();
    assert!(!login.clean_field("champ_qui_nexiste_pas").await);
}

// ═══════════════════════════════════════════════════════════════
// RuniqueForm::clean  (forms/traits/runique_form.rs — impl par défaut)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_clean_retourne_ok_par_defaut() {
    let mut login = login_form();
    assert!(login.clean().await.is_ok());
}

// ═══════════════════════════════════════════════════════════════
// RuniqueForm::is_valid  (forms/traits/runique_form.rs — impl par défaut)
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_is_valid_invalide_sans_donnees() {
    // username est required → formulaire invalide si soumis (POST) sans données
    let mut form = Forms::new("csrf_token");
    LoginAdmin::register_fields(&mut form);
    let data: HashMap<String, String> = HashMap::new();
    form.fill(&data, Method::POST);
    let mut login = LoginAdmin::from_form(form);
    assert!(!login.is_valid().await);
}

#[tokio::test]
async fn test_is_valid_invalide_username_vide() {
    let mut form = Forms::new("csrf_token");
    LoginAdmin::register_fields(&mut form);
    let data: HashMap<String, String> = HashMap::new();
    form.fill(&data, Method::POST);
    let mut login = LoginAdmin::from_form(form);
    assert!(!login.is_valid().await);
}

#[tokio::test]
async fn test_is_valid_toujours_invalide_sans_password_meme_username_rempli() {
    let mut form = Forms::new("csrf_token");
    LoginAdmin::register_fields(&mut form);
    form.add_value("username", "admin");
    form.add_value("csrf_token", "csrf_token");
    let mut login = LoginAdmin::from_form(form);
    // password est required : même username + CSRF valides, is_valid() doit
    // rester false tant que password n'est pas fourni.
    assert!(!login.is_valid().await);
}
