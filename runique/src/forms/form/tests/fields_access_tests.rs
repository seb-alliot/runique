use std::sync::Arc;

use super::Forms;
use crate::{
    forms::{
        constants::FORM_NAME_KEY,
        fields::{BinaryField, FileField, FileSize, TextField},
    },
    security::csrf::CSRF_TOKEN_KEY,
};

fn names(form: &Forms) -> Vec<&str> {
    form.fields().keys().map(String::as_str).collect()
}

#[test]
fn every_way_to_add_a_field_gives_it_the_form_name_and_the_nonce() {
    let mut form = Forms::new("csrf");
    form.set_name("article");
    form.set_csp_nonce("n1");

    form.field(&TextField::text("typed"));
    form.field_generic(TextField::text("generic").into());
    form.field_choices("choices", "Choices", vec![("a".into(), "A".into())]);

    assert_eq!(
        names(&form),
        [FORM_NAME_KEY, CSRF_TOKEN_KEY, "typed", "generic", "choices"]
    );
    for (name, field) in form.fields() {
        let config = field.get_field_config();
        assert_eq!(config.form_name, Some("article"), "{name}");
        assert_eq!(config.csp_nonce.as_deref(), Some("n1"), "{name}");
    }
}

// `field_choices` always makes a list: no file to limit.
#[test]
fn every_way_to_add_a_file_field_holds_it_to_the_server_limit() {
    let mut tera = tera::Tera::default();
    tera.add_raw_template(
        "t",
        "{% component form.component.file(max_size, ...rest) %}{{ max_size }}\
             {% endcomponent form.component.file %}",
    )
    .unwrap();
    let tera = Arc::new(tera);
    let mut form = Forms::new("csrf");
    form.cap_uploads_to_server(100);

    form.field(&FileField::any("typed").max_size(FileSize::bytes(500)));
    form.field_generic(BinaryField::new("generic").into());
    form.field(&FileField::any("smaller").max_size(FileSize::bytes(30)));

    let limit = |name: &str| form.fields()[name].render(&tera).unwrap();
    assert_eq!(limit("typed"), "100");
    assert_eq!(limit("generic"), "100");
    assert_eq!(limit("smaller"), "30", "under the server: kept");
}

#[test]
fn field_mut_changes_a_registered_field_and_never_adds_one() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("title"));

    form.field_mut("title").unwrap().set_value("Hello");
    assert_eq!(form.fields()["title"].value(), "Hello");

    assert!(form.field_mut("unknown").is_none());
    assert_eq!(names(&form), [FORM_NAME_KEY, CSRF_TOKEN_KEY, "title"]);
}

#[test]
fn fields_mut_reaches_every_field_in_order() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("title"));
    form.field(&TextField::text("body"));

    let mut seen = Vec::new();
    for (name, field) in form.fields_mut() {
        field.set_label("changed");
        seen.push(name.clone());
    }
    assert_eq!(seen, [FORM_NAME_KEY, CSRF_TOKEN_KEY, "title", "body"]);
    assert!(form.fields().values().all(|f| f.label() == "changed"));
}

#[cfg(feature = "admin")]
#[test]
fn dropping_or_ordering_fields_leaves_the_internal_ones_first() {
    let mut form = Forms::new("csrf");
    for name in ["a", "b", "c"] {
        form.field(&TextField::text(name));
    }

    form.keep_fields(|name| name == "a" || name == "c");
    assert_eq!(names(&form), [FORM_NAME_KEY, CSRF_TOKEN_KEY, "a", "c"]);

    // Even a position given to the token doesn't move it.
    form.order_fields(|name| ["c", "a", CSRF_TOKEN_KEY].iter().position(|n| *n == name));
    assert_eq!(names(&form), [FORM_NAME_KEY, CSRF_TOKEN_KEY, "c", "a"]);
}
