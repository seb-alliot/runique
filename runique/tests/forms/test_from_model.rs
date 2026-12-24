//! Tests : `RuniqueForm::from_model`, le formulaire d'une page de modification.
//! Rempli depuis la ligne quand la requête ne renvoie pas ce formulaire, saisie
//! gardée quand elle le renvoie.

use std::collections::HashMap;

use axum::http::Method;
use runique::{
    forms::{
        constants::FORM_NAME_KEY,
        fields::text::TextField,
        form::Forms,
        traits::runique_form::{FormAccess, RuniqueForm},
    },
    http::Request,
    prelude::ValidationForm,
    security::constants::CSRF_TOKEN_KEY,
};
use serde::Serialize;

use crate::helpers::{handler_req::build_handler_req, server::build_engine};

const NAME: &str = "article";

struct ArticleForm {
    form: Forms,
}

impl FormAccess for ArticleForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("title").required());
        form.field(&TextField::text("summary"));
        form.field(&TextField::password("password"));
    }
    runique::impl_form_access!();
}

impl RuniqueForm for ArticleForm {}

#[derive(Serialize)]
struct Article {
    title: &'static str,
    summary: Option<&'static str>,
    password: &'static str,
    csrf_token: &'static str,
    runique_form: &'static str,
}

const SAVED: Article = Article {
    title: "Saved title",
    summary: Some("Saved summary"),
    password: "saved password",
    csrf_token: "saved token",
    runique_form: "saved name",
};

/// A request sending back `fields` as the form `sent`, or no form at all.
async fn request(method: Method, sent: Option<&str>, fields: &[(&str, &str)]) -> Request {
    let mut body: HashMap<String, String> = fields
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect();
    if let Some(name) = sent {
        body.insert(FORM_NAME_KEY.to_string(), name.to_string());
    }
    build_handler_req(build_engine().await, None, body, method).await
}

fn value<'a>(form: &'a ArticleForm, name: &str) -> &'a str {
    form.forms().fields()[name].value()
}

#[tokio::test]
async fn a_form_not_sent_shows_the_model() {
    let request = request(Method::GET, None, &[]).await;
    let form = ArticleForm::from_model(&request, NAME, &SAVED);
    assert_eq!(value(&form, "title"), "Saved title");
    assert_eq!(value(&form, "summary"), "Saved summary");
    assert!(!form.is_submitted());
}

#[tokio::test]
async fn a_form_sent_back_keeps_what_was_typed() {
    let request = request(
        Method::POST,
        Some(NAME),
        &[("title", "Typed title"), ("summary", "")],
    )
    .await;
    let form = ArticleForm::from_model(&request, NAME, &SAVED);
    assert_eq!(value(&form, "title"), "Typed title");
    assert_eq!(value(&form, "summary"), "", "emptied, not filled again");
    assert!(form.is_submitted());
    assert!(ValidationForm::try_form(form, &request).await.is_ok());
}

/// A GET form sent back empty isn't "submitted", but it was sent: what was
/// emptied stays empty.
#[tokio::test]
async fn a_get_form_sent_back_empty_is_not_filled() {
    let request = request(Method::GET, Some(NAME), &[("title", ""), ("summary", "")]).await;
    let form = ArticleForm::from_model(&request, NAME, &SAVED);
    assert!(!form.is_submitted());
    assert_eq!(value(&form, "title"), "");
    assert_eq!(value(&form, "summary"), "");
}

/// Another form of the page was sent: this one still shows the model.
#[tokio::test]
async fn another_form_sent_leaves_this_one_showing_the_model() {
    let request = request(Method::POST, Some("other"), &[("title", "Typed title")]).await;
    let form = ArticleForm::from_model(&request, NAME, &SAVED);
    assert_eq!(value(&form, "title"), "Saved title");
    assert!(!form.is_submitted());
}

#[tokio::test]
async fn the_password_the_token_and_the_name_are_not_filled() {
    // The keys `Article` declares are those of the two internal fields.
    assert_eq!(
        (CSRF_TOKEN_KEY, FORM_NAME_KEY),
        ("csrf_token", "runique_form")
    );

    let request = request(Method::GET, None, &[]).await;
    let form = ArticleForm::from_model(&request, NAME, &SAVED);
    assert_eq!(value(&form, "password"), "");
    assert_eq!(
        value(&form, CSRF_TOKEN_KEY),
        form.forms().session_csrf_token
    );
    assert_eq!(value(&form, FORM_NAME_KEY), NAME);
}
