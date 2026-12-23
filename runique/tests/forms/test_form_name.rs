//! Tests du nom du formulaire (`FormNameField`, `ValidationForm::try_form`) :
//! champ caché `runique_form`, ordre des champs, `id` préfixés, rendu qui
//! échoue sur un formulaire jamais nommé.
//!
//! Rendus avec les vrais templates de `templates/form/` et les filtres
//! Runique : c'est le seul niveau où l'erreur Tera du nom manquant se voit.

use std::{collections::HashMap, sync::Arc};

use axum::http::Method;
use runique::{
    forms::{
        constants::FORM_NAME_KEY,
        fields::text::TextField,
        form::Forms,
        renderer::FormRenderer,
        traits::runique_form::{FormAccess, RuniqueForm, build_form_for_test},
    },
    prelude::ValidationForm,
    security::constants::CSRF_TOKEN_KEY,
    templates::register_asset_filters,
    utils::aliases::new_registry,
};
use serde_json::Value;
use tera::Tera;

use crate::helpers::{
    handler_req::build_handler_req,
    server::{build_engine, build_engine_with},
};

struct SearchForm {
    form: Forms,
}

impl FormAccess for SearchForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("q").label("Q"));
    }
    fn from_form(form: Forms) -> Self {
        Self { form }
    }
    fn forms(&self) -> &Forms {
        &self.form
    }
    fn forms_mut(&mut self) -> &mut Forms {
        &mut self.form
    }
}

impl RuniqueForm for SearchForm {}

/// Tera configurée comme celle du framework, avec les templates de champs réels.
fn tera() -> Arc<Tera> {
    let mut tera = Tera::default();
    tera.autoescape_on(vec!["html", "xml"]);
    register_asset_filters(
        &mut tera,
        "/static".to_string(),
        "/media".to_string(),
        "/runique/static".to_string(),
        "/runique/media".to_string(),
        new_registry(),
    );
    tera.add_raw_templates(vec![
        (
            "form.internal.form_name",
            include_str!("../../templates/form/internal/form_name.html"),
        ),
        (
            "form.component.text",
            include_str!("../../templates/form/component/text.html"),
        ),
        ("csrf.html", include_str!("../../templates/csrf/csrf.html")),
    ])
    .unwrap();
    Arc::new(tera)
}

/// Un formulaire nommé comme `request.form(name)` le nomme, passé par
/// `try_form` (GET nu : jamais validé, revient en `Err`).
async fn named(name: &'static str) -> SearchForm {
    let engine = build_engine().await;
    let request = build_handler_req(engine, None, HashMap::new(), Method::GET).await;
    let form = build_form_for_test::<SearchForm>(tera(), "tok", name);
    ValidationForm::try_form(form, &request)
        .await
        .err()
        .expect("a bare GET never validates")
}

/// A form built without a name, as nothing in Runique builds one anymore.
fn unnamed() -> SearchForm {
    let mut forms = Forms::new("tok");
    forms.set_renderer(FormRenderer::new(tera()));
    SearchForm::register_fields(&mut forms);
    SearchForm::from_form(forms)
}

fn json(form: &SearchForm) -> Value {
    serde_json::to_value(form.forms()).unwrap()
}

struct ScriptForm {
    form: Forms,
}

impl FormAccess for ScriptForm {
    fn register_fields(form: &mut Forms) {
        form.add_js(&["js/a.js"]);
    }
    fn from_form(form: Forms) -> Self {
        Self { form }
    }
    fn forms(&self) -> &Forms {
        &self.form
    }
    fn forms_mut(&mut self) -> &mut Forms {
        &mut self.form
    }
}

impl RuniqueForm for ScriptForm {}

/// What `request.form` renders for a form with a script, under `nonce`.
async fn script_tag(nonce: Option<&str>) -> String {
    let mut js_tera = Tera::default();
    js_tera.autoescape_on(vec!["html", "xml"]);
    register_asset_filters(
        &mut js_tera,
        "/static".to_string(),
        "/media".to_string(),
        "/runique/static".to_string(),
        "/runique/media".to_string(),
        new_registry(),
    );
    js_tera
        .add_raw_templates(vec![
            (
                "js_files.html",
                include_str!("../../templates/asset/js.html"),
            ),
            (
                "form.internal.form_name",
                include_str!("../../templates/form/internal/form_name.html"),
            ),
            ("csrf.html", include_str!("../../templates/csrf/csrf.html")),
        ])
        .unwrap();
    let engine = build_engine_with(|e| e.tera = Arc::new(js_tera)).await;
    let mut request = build_handler_req(engine, None, HashMap::new(), Method::GET).await;
    if let Some(nonce) = nonce {
        request.context.insert("csp_nonce", nonce);
    }
    let form: ScriptForm = request.form("script");
    serde_json::to_value(form.forms()).unwrap()["rendered_js"]
        .as_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn a_form_from_the_request_gives_its_script_the_requests_nonce() {
    let tag = script_tag(Some("n0nc3")).await;
    assert!(tag.contains(r#"nonce="n0nc3""#), "{tag}");
}

#[tokio::test]
async fn a_request_without_a_nonce_gives_no_nonce_attribute() {
    for nonce in [None, Some("")] {
        let tag = script_tag(nonce).await;
        assert!(tag.contains("js/a.js"), "{nonce:?}: {tag}");
        assert!(!tag.contains("nonce="), "{nonce:?}: {tag}");
    }
}

// ── Ordre des champs ─────────────────────────────────────────────────────────

#[test]
fn the_form_name_comes_first_and_csrf_second() {
    let form = unnamed();
    let keys: Vec<&str> = form.forms().fields().keys().map(String::as_str).collect();
    assert_eq!(&keys[..3], &[FORM_NAME_KEY, CSRF_TOKEN_KEY, "q"]);
}

// ── Rendu complet ────────────────────────────────────────────────────────────

#[tokio::test]
async fn a_named_form_renders_its_name_first_then_csrf_then_its_fields() {
    let html = json(&named("search").await)["html"]
        .as_str()
        .unwrap()
        .to_string();
    let name = html
        .find(r#"<input type="hidden" name="runique_form" value="search">"#)
        .expect("the name field must be rendered");
    let csrf = html.find(r#"name="csrf_token""#).expect("csrf rendered");
    let field = html.find(r#"name="q""#).expect("field rendered");
    assert!(
        name < csrf && csrf < field,
        "order must be name, csrf, fields"
    );
    assert!(!html.contains("Render error"));
}

#[test]
fn an_unnamed_form_fails_to_render_visibly() {
    let html = json(&unnamed())["html"].as_str().unwrap().to_string();
    assert!(
        html.contains("Render error") && html.contains("form.internal.form_name"),
        "a form try_form never named must not render silently, got: {html}"
    );
    assert!(!html.contains(r#"name="runique_form""#));
}

#[tokio::test]
async fn the_form_name_is_escaped_in_its_hidden_field() {
    let html = json(&named("a\"b").await)["html"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(html.contains(r#"value="a&quot;b""#), "got: {html}");
    assert!(!html.contains(r#"value="a"b""#));
}

// ── id HTML préfixés ─────────────────────────────────────────────────────────

#[tokio::test]
async fn field_ids_and_labels_carry_the_form_name() {
    let html = json(&named("search").await)["html"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(html.contains(r#"id="id_search-q""#), "got: {html}");
    assert!(html.contains(r#"for="id_search-q""#));
    assert!(html.contains(r#"id="container_search-q""#));
    assert!(!html.contains(r#"id="id_q""#));
}

#[tokio::test]
async fn two_forms_with_the_same_field_get_different_ids() {
    let a = json(&named("first").await)["html"]
        .as_str()
        .unwrap()
        .to_string();
    let b = json(&named("second").await)["html"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(a.contains(r#"id="id_first-q""#));
    assert!(b.contains(r#"id="id_second-q""#));
}

#[tokio::test]
async fn the_csrf_field_has_no_id() {
    let html = json(&named("search").await)["html"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(!html.contains("id_csrf_token"));
    assert!(html.contains(r#"name="csrf_token""#));
}

// ── Rendu champ par champ ────────────────────────────────────────────────────

#[tokio::test]
async fn a_named_form_pre_renders_its_name_field() {
    let rendered = json(&named("search").await)["rendered_fields"][FORM_NAME_KEY]
        .as_str()
        .unwrap()
        .to_string();
    assert!(rendered.contains(r#"value="search""#), "got: {rendered}");
}

#[test]
fn an_unnamed_form_shows_the_failed_field_instead_of_dropping_it() {
    let rendered = json(&unnamed())["rendered_fields"][FORM_NAME_KEY]
        .as_str()
        .expect("a failed field must stay in rendered_fields")
        .to_string();
    assert!(rendered.contains("Render error"), "got: {rendered}");
}

#[tokio::test]
async fn field_by_field_rendering_injects_the_name_then_csrf_before_the_first_field() {
    let mut page = Tera::default();
    page.register_filter("form", runique::templates::form::FormFilter);
    page.add_raw_template("t", "{{ f | form(field='q') }}")
        .unwrap();
    let mut ctx = tera::Context::new();
    ctx.insert("f", &json(&named("search").await));
    let out = page.render("t", &ctx).unwrap();

    let name = out.find("runique_form").expect("name injected");
    let csrf = out.find("csrf_token").expect("csrf injected");
    let field = out.find(r#"id="id_search-q""#).expect("field rendered");
    assert!(name < csrf && csrf < field, "got: {out}");
}

// ── Valeur du nom : posée par try_form seulement ─────────────────────────────

#[tokio::test]
async fn clear_values_keeps_the_form_name() {
    let mut form = named("search").await;
    form.forms_mut().add_value("q", "rust");
    form.forms_mut().clear_values();
    assert_eq!(form.forms().fields()[FORM_NAME_KEY].value(), "search");
    assert_eq!(form.forms().fields()["q"].value(), "");
}

#[test]
fn setting_the_name_by_hand_does_not_mark_the_form_submitted() {
    let mut form = unnamed();
    form.forms_mut().add_value(FORM_NAME_KEY, "search");
    assert!(!form.is_submitted());

    let mut form = unnamed();
    form.forms_mut().add_value("q", "rust");
    assert!(form.is_submitted());
}
