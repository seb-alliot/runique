//! Tests : `ValidationForm<F>` (`forms/validation_form.rs`) et les hooks
//! `allow_get`/`allow_post` de `RuniqueForm`.
//!
//! Chaque test vérifie un résultat concret (Ok/Err, contenu des erreurs, valeur
//! nettoyée), pas seulement "ça n'a pas planté".

use std::collections::HashMap;

use axum::http::Method;
use runique::{
    forms::{
        fields::text::TextField,
        form::Forms,
        traits::runique_form::{FormAccess, RuniqueForm},
    },
    prelude::ValidationForm,
};

use crate::helpers::{handler_req::build_handler_req, server::build_engine};

const NAME: &str = "f";

/// `data` plus the form's name, as sent back by a form `try_form` named `NAME`.
fn named(mut data: HashMap<String, String>) -> HashMap<String, String> {
    data.insert(
        runique::forms::constants::FORM_NAME_KEY.to_string(),
        NAME.to_string(),
    );
    data
}

// ═══════════════════════════════════════════════════════════════
// Formulaire minimal — un seul champ requis. `allow_post` retombe sur le
// défaut (`is_submitted()`) ; `allow_get` est explicitement surchargé —
// son défaut est `false` (sécurité), un formulaire de recherche GET est le
// cas qui doit explicitement opter pour l'auto-validation.
// ═══════════════════════════════════════════════════════════════

struct SearchForm {
    form: Forms,
}

impl FormAccess for SearchForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("q").required());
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

impl RuniqueForm for SearchForm {
    fn allow_get(&self, _request: &runique::http::Request) -> bool {
        self.is_submitted()
    }
}

#[tokio::test]
async fn get_without_data_is_err_and_has_no_field_errors() {
    let engine = build_engine().await;
    let request = build_handler_req(engine, None, named(HashMap::new()), Method::GET).await;
    let form: SearchForm = request.form(NAME);

    match ValidationForm::try_form(form, &request).await {
        Ok(_) => panic!("a bare GET with no data must not validate"),
        Err(form) => {
            // allow_get() returned false before is_valid() ever ran — no
            // "required" error should have been set on the field.
            assert!(
                !form.forms().has_errors(),
                "no validation attempt should mean no field errors"
            );
        }
    }
}

#[tokio::test]
async fn get_with_data_validates_and_returns_ok() {
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("q".to_string(), "rust".to_string());
    let request = build_handler_req(engine, None, named(data), Method::GET).await;
    let form: SearchForm = request.form(NAME);

    match ValidationForm::try_form(form, &request).await {
        Ok(validated) => {
            assert_eq!(validated.cleaned::<String>("q"), Some("rust".to_string()));
        }
        Err(_) => panic!("a GET search form with data must validate"),
    }
}

#[tokio::test]
async fn post_missing_required_field_is_err_with_field_error() {
    let engine = build_engine().await;
    let request = build_handler_req(engine, None, named(HashMap::new()), Method::POST).await;
    let form: SearchForm = request.form(NAME);

    match ValidationForm::try_form(form, &request).await {
        Ok(_) => panic!("POST with a missing required field must not validate"),
        Err(form) => {
            let errors = form.forms().errors();
            assert!(
                errors.contains_key("q"),
                "the required field must carry its own error, got: {errors:?}"
            );
        }
    }
}

#[tokio::test]
async fn post_with_data_validates_and_into_form_returns_the_form() {
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("q".to_string(), "runique".to_string());
    let request = build_handler_req(engine, None, named(data), Method::POST).await;
    let form: SearchForm = request.form(NAME);

    let validated = ValidationForm::try_form(form, &request)
        .await
        .unwrap_or_else(|_| panic!("POST with valid data must validate"));

    let form = validated.into_form();
    assert_eq!(form.cleaned::<String>("q"), Some("runique".to_string()));
}

// ═══════════════════════════════════════════════════════════════
// allow_get/allow_post — surcharge explicite
// ═══════════════════════════════════════════════════════════════

struct AlwaysPostOnlyForm {
    form: Forms,
}

impl FormAccess for AlwaysPostOnlyForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("name"));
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

impl RuniqueForm for AlwaysPostOnlyForm {
    // Explicit override matching the (now-default) `false` — kept to assert
    // the override mechanism itself still works, independent of the default.
    fn allow_get(&self, _request: &runique::http::Request) -> bool {
        false
    }
}

#[tokio::test]
async fn explicit_allow_get_false_blocks_validation_even_with_data() {
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("name".to_string(), "alice".to_string());
    let request = build_handler_req(engine, None, named(data), Method::GET).await;
    let form: AlwaysPostOnlyForm = request.form(NAME);

    match ValidationForm::try_form(form, &request).await {
        Ok(_) => panic!("allow_get() override returning false must block validation"),
        Err(form) => {
            // Never attempted: no error should have been recorded either.
            assert!(!form.forms().has_errors());
        }
    }
}

// ═══════════════════════════════════════════════════════════════
// Honeypot — `Request::form()`'s anti-bot trap detection (regression test
// for the `self.is_post()` → `self.method == Method::POST` inlining in
// `context/template.rs`, done when `Request::is_get/is_post/is_put/is_delete`
// were removed as dead API surface).
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn honeypot_filled_on_post_forces_invalid() {
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("q".to_string(), "rust".to_string());
    data.insert("hp_trap".to_string(), "i_am_a_bot".to_string());
    let mut request = build_handler_req(engine, None, named(data), Method::POST).await;
    request.honeypot = Some("hp_trap".to_string());

    let mut form: SearchForm = request.form(NAME);
    assert!(
        !form.is_valid().await,
        "a filled honeypot field must force the form invalid on POST"
    );
}

/// Every method that writes checks the trap, not only POST.
#[tokio::test]
async fn honeypot_is_checked_on_every_writing_method() {
    for method in [Method::PUT, Method::PATCH, Method::DELETE] {
        let engine = build_engine().await;
        let mut data = HashMap::new();
        data.insert("q".to_string(), "rust".to_string());
        data.insert("hp_trap".to_string(), "i_am_a_bot".to_string());
        let mut request = build_handler_req(engine, None, named(data), method.clone()).await;
        request.honeypot = Some("hp_trap".to_string());
        let mut form: SearchForm = request.form(NAME);
        assert!(!form.is_valid().await, "filled trap on {method}");

        let engine = build_engine().await;
        let mut data = HashMap::new();
        data.insert("q".to_string(), "rust".to_string());
        let mut request = build_handler_req(engine, None, named(data), method.clone()).await;
        request.honeypot = Some("hp_trap".to_string());
        let mut form: SearchForm = request.form(NAME);
        assert!(form.is_valid().await, "empty trap on {method}");
    }
}

#[tokio::test]
async fn honeypot_empty_on_post_does_not_force_invalid() {
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("q".to_string(), "rust".to_string());
    let mut request = build_handler_req(engine, None, named(data), Method::POST).await;
    request.honeypot = Some("hp_trap".to_string());

    let mut form: SearchForm = request.form(NAME);
    assert!(
        form.is_valid().await,
        "an empty honeypot field must not force the form invalid"
    );
}

#[tokio::test]
async fn honeypot_filled_on_get_does_not_force_invalid() {
    // The honeypot check is POST-only — a filled trap field on a GET (e.g. a
    // crawler replaying query params back) must not trip it. This is exactly
    // the branch that used to read `self.is_post()`.
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("q".to_string(), "rust".to_string());
    data.insert("hp_trap".to_string(), "i_am_a_bot".to_string());
    let mut request = build_handler_req(engine, None, named(data), Method::GET).await;
    request.honeypot = Some("hp_trap".to_string());

    let mut form: SearchForm = request.form(NAME);
    assert!(
        form.is_valid().await,
        "honeypot check is POST-only — a filled trap on GET must not force invalid"
    );
}

// ═══════════════════════════════════════════════════════════════
// try_form — plusieurs formulaires sur une page : seul celui dont le nom
// revient dans la requête est validé, les autres repartent sans erreur
// ═══════════════════════════════════════════════════════════════

use runique::forms::constants::FORM_NAME_KEY;

fn named_data(name: Option<&str>, q: Option<&str>) -> HashMap<String, String> {
    let mut data = HashMap::new();
    if let Some(name) = name {
        data.insert(FORM_NAME_KEY.to_string(), name.to_string());
    }
    if let Some(q) = q {
        data.insert("q".to_string(), q.to_string());
    }
    data
}

#[tokio::test]
async fn try_form_validates_when_its_name_is_sent() {
    let engine = build_engine().await;
    let data = named_data(Some("search"), Some("rust"));
    let request = build_handler_req(engine, None, data, Method::POST).await;
    let form: SearchForm = request.form("search");

    let validated = ValidationForm::try_form(form, &request)
        .await
        .unwrap_or_else(|_| panic!("the form whose name was sent must validate"));
    assert_eq!(validated.cleaned::<String>("q"), Some("rust".to_string()));
}

#[tokio::test]
async fn try_form_with_its_name_still_reports_field_errors() {
    let engine = build_engine().await;
    let data = named_data(Some("search"), None);
    let request = build_handler_req(engine, None, data, Method::POST).await;
    let form: SearchForm = request.form("search");

    match ValidationForm::try_form(form, &request).await {
        Ok(_) => panic!("the sent form with a missing required field must not validate"),
        Err(form) => {
            assert!(
                form.forms().has_errors(),
                "the sent form must show its own validation errors"
            );
            assert!(form.is_submitted(), "sent and refused: its message shows");
        }
    }
}

#[tokio::test]
async fn try_form_with_another_name_is_err_without_field_errors() {
    let engine = build_engine().await;
    let data = named_data(Some("other"), None);
    let request = build_handler_req(engine, None, data, Method::POST).await;
    let form: SearchForm = request.form("search");

    match ValidationForm::try_form(form, &request).await {
        Ok(_) => panic!("a POST sent by another form must not validate this one"),
        Err(form) => {
            assert!(
                !form.forms().has_errors(),
                "is_valid() must not run on a form that wasn't sent"
            );
            assert!(
                !form.is_submitted(),
                "another form was sent, not this one, POST or not"
            );
        }
    }
}

#[tokio::test]
async fn try_form_without_any_name_is_err_without_field_errors() {
    let engine = build_engine().await;
    let data = named_data(None, Some("rust"));
    let request = build_handler_req(engine, None, data, Method::POST).await;
    let form: SearchForm = request.form("search");

    match ValidationForm::try_form(form, &request).await {
        Ok(_) => panic!("a POST carrying no form name must bind no named form"),
        Err(form) => {
            assert!(!form.forms().has_errors());
            assert!(!form.is_submitted());
        }
    }
}

/// Two forms filled from one POST: only the one whose name came back is
/// submitted, so a handler shows the error message under that one only.
#[tokio::test]
async fn of_two_forms_only_the_one_sent_is_submitted() {
    let engine = build_engine().await;
    let data = named_data(Some("search"), None);
    let request = build_handler_req(engine, None, data, Method::POST).await;
    let sent: SearchForm = request.form("search");
    let other: SearchForm = request.form("filter");

    let Err(sent) = ValidationForm::try_form(sent, &request).await else {
        panic!("missing required field: refused");
    };
    let Err(other) = ValidationForm::try_form(other, &request).await else {
        panic!("not sent: not validated");
    };
    assert!(sent.is_submitted());
    assert!(!other.is_submitted());
}

/// A GET search sent with its name but no value stays unsent: no
/// "required" error on the first display, as `fill` decided.
#[tokio::test]
async fn a_get_search_sent_empty_stays_unsent() {
    let engine = build_engine().await;
    let empty = named_data(Some("search"), Some(""));
    let request = build_handler_req(engine.clone(), None, empty, Method::GET).await;
    let form: SearchForm = request.form("search");
    let Err(form) = ValidationForm::try_form(form, &request).await else {
        panic!("nothing to validate");
    };
    assert!(!form.is_submitted());
    assert!(!form.forms().has_errors());

    let filled = named_data(Some("search"), Some("rust"));
    let request = build_handler_req(engine, None, filled, Method::GET).await;
    let form: SearchForm = request.form("search");
    assert!(
        ValidationForm::try_form(form, &request).await.is_ok(),
        "with a value it is sent, and validates"
    );
}

#[tokio::test]
async fn try_form_puts_its_name_in_the_form_name_field() {
    let engine = build_engine().await;
    let request = build_handler_req(engine, None, HashMap::new(), Method::GET).await;
    let form: SearchForm = request.form("search");

    let form = ValidationForm::try_form(form, &request)
        .await
        .err()
        .expect("a bare GET never validates");
    assert_eq!(form.forms().fields()[FORM_NAME_KEY].value(), "search");
}

#[tokio::test]
async fn a_form_carries_the_name_request_form_gave_it() {
    let engine = build_engine().await;
    let request = build_handler_req(engine, None, HashMap::new(), Method::GET).await;
    let form: SearchForm = request.form("search");
    assert_eq!(form.forms().fields()[FORM_NAME_KEY].value(), "search");
}

#[tokio::test]
async fn the_form_name_is_never_filled_from_the_request() {
    let engine = build_engine().await;
    let data = named_data(Some("other"), Some("rust"));
    let request = build_handler_req(engine, None, data, Method::POST).await;
    let form: SearchForm = request.form("search");
    assert_eq!(form.forms().fields()[FORM_NAME_KEY].value(), "search");
}

// ═══════════════════════════════════════════════════════════════
// The name given by `request.form(name)`: only the form sent back is filled
// ═══════════════════════════════════════════════════════════════

/// Two forms of a page sharing a field name: the one sent gets the value, the
/// other stays as built: it never shows what was typed in the first.
#[tokio::test]
async fn only_the_form_sent_is_filled_even_with_a_shared_field_name() {
    let engine = build_engine().await;
    let data = named_data(Some("search"), Some("rust"));
    let request = build_handler_req(engine, None, data, Method::POST).await;

    let sent: SearchForm = request.form("search");
    let other: SearchForm = request.form("filter");

    assert_eq!(sent.forms().fields()["q"].value(), "rust");
    assert!(sent.is_submitted());
    assert_eq!(other.forms().fields()["q"].value(), "", "never filled");
    assert!(!other.is_submitted());
    assert_eq!(other.cleaned::<String>("q"), None);
}

/// A failed CSRF check marks the form that was sent, not the other forms of
/// the page.
#[tokio::test]
async fn a_csrf_failure_shows_on_the_form_sent_only() {
    let engine = build_engine().await;
    let data = named_data(Some("search"), Some("rust"));
    let mut request = build_handler_req(engine, None, data, Method::POST).await;
    request.prisme.csrf_valid = false;

    let sent: SearchForm = request.form("search");
    let other: SearchForm = request.form("filter");

    assert!(!sent.forms().errors.is_empty(), "the sent form says why");
    assert!(
        other.forms().errors.is_empty(),
        "the other form says nothing"
    );
}

/// A first display carries no name back: the form is built empty, and the
/// handler's prefill stays on it.
#[tokio::test]
async fn a_first_display_is_not_filled_and_keeps_its_prefill() {
    let engine = build_engine().await;
    let data = HashMap::from([("q".to_string(), "from-the-url".to_string())]);
    let request = build_handler_req(engine, None, data, Method::GET).await;

    let mut form: SearchForm = request.form("search");
    assert_eq!(form.forms().fields()["q"].value(), "", "no name sent back");
    form.add_value("q", "prefilled");
    let Err(form) = ValidationForm::try_form(form, &request).await else {
        panic!("a first display never validates");
    };
    assert_eq!(form.forms().fields()["q"].value(), "prefilled");
    assert!(!form.is_submitted(), "a prefill isn't a submission");
}

struct PriceForm {
    form: Forms,
}

impl FormAccess for PriceForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("prix"));
        form.field(&TextField::text("note"));
        form.field_readonly("prix", true);
        form.add_value("prix", "10");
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

impl RuniqueForm for PriceForm {}

/// A readonly field keeps the value set by code: the one the visitor sends
/// back is never read, while a free field takes it.
#[tokio::test]
async fn a_readonly_field_keeps_its_value_whatever_is_sent() {
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("prix".to_string(), "0".to_string());
    data.insert("note".to_string(), "hello".to_string());
    let request = build_handler_req(engine, None, named(data), Method::POST).await;
    let form: PriceForm = request.form(NAME);
    assert_eq!(form.cleaned::<String>("prix").as_deref(), Some("10"));
    assert_eq!(form.cleaned::<String>("note").as_deref(), Some("hello"));
}

// ═══════════════════════════════════════════════════════════════
// Défauts de `allow_get` / `allow_post` (survivants cargo-mutants, 2026-12-04)
// ═══════════════════════════════════════════════════════════════

/// A form that overrides neither hook.
struct DefaultHooksForm {
    form: Forms,
}

impl FormAccess for DefaultHooksForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("q").required());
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

impl RuniqueForm for DefaultHooksForm {}

#[tokio::test]
async fn by_default_a_get_never_validates_even_sent_with_data() {
    let engine = build_engine().await;
    let mut data = HashMap::new();
    data.insert("q".to_string(), "rust".to_string());
    let request = build_handler_req(engine, None, named(data), Method::GET).await;
    let form: DefaultHooksForm = request.form(NAME);

    assert!(form.is_submitted(), "the data did reach the form");
    assert!(
        !form.allow_get(&request),
        "a crafted link validates nothing"
    );
    let Err(form) = ValidationForm::try_form(form, &request).await else {
        panic!("a GET validated by default");
    };
    assert!(!form.forms().has_errors(), "is_valid() never ran");
}

#[tokio::test]
async fn by_default_a_writing_method_validates_only_a_submitted_form() {
    let engine = build_engine().await;

    // DELETE sent empty: named, but nothing filled, so not submitted.
    let request =
        build_handler_req(engine.clone(), None, named(HashMap::new()), Method::DELETE).await;
    let form: DefaultHooksForm = request.form(NAME);
    assert!(!form.is_submitted());
    assert!(!form.allow_post(&request));
    let Err(form) = ValidationForm::try_form(form, &request).await else {
        panic!("an unsubmitted form validated");
    };
    assert!(
        !form.forms().has_errors(),
        "is_valid() never ran: no required error"
    );

    // The same method with a value: submitted, validated.
    let mut data = HashMap::new();
    data.insert("q".to_string(), "rust".to_string());
    let request =
        build_handler_req(engine.clone(), None, named(data.clone()), Method::DELETE).await;
    let form: DefaultHooksForm = request.form(NAME);
    assert!(form.is_submitted());
    assert!(form.allow_post(&request));
    assert!(ValidationForm::try_form(form, &request).await.is_ok());

    // A POST is always a submission, even empty: its required error shows.
    let request = build_handler_req(engine, None, named(HashMap::new()), Method::POST).await;
    let form: DefaultHooksForm = request.form(NAME);
    assert!(form.allow_post(&request));
    let Err(form) = ValidationForm::try_form(form, &request).await else {
        panic!("a required field left empty validated");
    };
    assert!(form.forms().errors().contains_key("q"));
}
