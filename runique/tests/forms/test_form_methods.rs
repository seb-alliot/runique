//! Tests : forms/form/mod.rs
//! Couvre : fill(), clear_values(), finalize(), database_error(), set_path_params(), sérialisation

use std::collections::HashMap;

use axum::http::Method;
use runique::{
    forms::{
        fields::{
            boolean::BooleanField,
            choice::{CheckboxField, ChoiceField, ChoiceOption, RadioField},
            text::TextField,
        },
        form::Forms,
        validator::ValidationError,
    },
    sea_orm::DbErr,
};

fn strmap(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

// ═══════════════════════════════════════════════════════════════
// fill()
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_fill_post_sets_values() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name").required());
    let data = strmap(&[("name", "Alice")]);
    form.fill(&data, Method::POST);
    assert_eq!(form.fields().get("name").unwrap().value(), "Alice");
}

#[tokio::test]
async fn test_fill_post_marks_submitted() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name"));
    let data = strmap(&[("name", "Bob")]);
    form.fill(&data, Method::POST);
    // POST est toujours submitted même si données vides
    assert!(form.is_valid().await.is_ok());
}

#[tokio::test]
async fn test_fill_patch_relaxes_password_required() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::password("pwd").required());
    form.fill(&HashMap::new(), Method::PATCH);
    // required relâché en PATCH → valide sans mot de passe
    assert!(form.is_valid().await.is_ok());
}

#[tokio::test]
async fn test_fill_put_relaxes_password_required() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::password("pwd").required());
    form.fill(&HashMap::new(), Method::PUT);
    assert!(form.is_valid().await.is_ok());
}

#[test]
fn test_fill_patch_keeps_other_fields_required() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name").required());
    form.field(&TextField::password("pwd").required());
    form.fill(&HashMap::new(), Method::PATCH);
    assert!(form.fields().get("name").unwrap().required());
    assert!(!form.fields().get("pwd").unwrap().required());
}

#[test]
fn test_fill_post_keeps_password_required() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::password("pwd").required());
    form.fill(&HashMap::new(), Method::POST);
    assert!(form.fields().get("pwd").unwrap().required());
}

#[tokio::test]
async fn test_fill_get_not_submitted_if_empty() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("q"));
    form.fill(&HashMap::new(), Method::GET);
    // GET sans données → non soumis → is_valid renvoie Ok(false) sans erreur
    let result = form.is_valid().await;
    assert!(result.is_ok());
}

#[test]
fn test_fill_post_skips_password_on_get() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::password("pwd").required());
    let data = strmap(&[("pwd", "secret")]);
    form.fill(&data, Method::GET);
    // GET : le champ password est sauté, valeur reste ""
    assert_eq!(form.fields().get("pwd").unwrap().value(), "");
}

#[test]
fn test_fill_normalizes_unchecked_checkbox_post() {
    let mut form = Forms::new("csrf");
    form.field(&BooleanField::new("newsletter"));
    // POST sans la case cochée → doit être normalisé à "false"
    form.fill(&HashMap::new(), Method::POST);
    assert_eq!(form.fields().get("newsletter").unwrap().value(), "false");
}

fn letters() -> Vec<ChoiceOption> {
    vec![ChoiceOption::new("a", "A"), ChoiceOption::new("b", "B")]
}

/// A browser sends nothing for a group, or a multiple list, with no choice
/// left: the field is empty, neither "false" nor its initial value.
#[tokio::test]
async fn test_fill_empties_an_absent_group_or_multiple_list() {
    let mut form = Forms::new("csrf");
    form.field(&CheckboxField::new("boxes").choices(letters()));
    form.field(&RadioField::new("radio").choices(letters()));
    form.field(&ChoiceField::new("list").choices(letters()).multiple());
    form.add_value("boxes", "a,b");
    form.add_value("list", "a,b");
    form.fill(&HashMap::new(), Method::POST);
    for name in ["boxes", "radio", "list"] {
        assert_eq!(form.fields().get(name).unwrap().value(), "", "{name}");
    }
    assert!(form.is_valid().await.unwrap(), "{:?}", form.errors());
}

#[tokio::test]
async fn test_fill_absent_required_group_is_required_not_invalid() {
    let mut form = Forms::new("csrf");
    form.field(&CheckboxField::new("boxes").choices(letters()));
    form.field(&RadioField::new("radio").choices(letters()));
    for name in ["boxes", "radio"] {
        let field = form.field_mut(name).unwrap();
        field.set_required(true, Some("needed"));
    }
    form.fill(&HashMap::new(), Method::POST);
    assert!(matches!(
        form.is_valid().await,
        Err(ValidationError::FieldValidation(_))
    ));
    for name in ["boxes", "radio"] {
        let error = form.fields().get(name).unwrap().error().unwrap();
        assert_eq!(error, "needed", "{name}");
    }
}

#[test]
fn test_fill_keeps_a_locked_group_and_an_absent_simple_list() {
    let mut form = Forms::new("csrf");
    form.field(&CheckboxField::new("boxes").choices(letters()));
    form.field(&ChoiceField::new("several").choices(letters()).multiple());
    form.field(&ChoiceField::new("one").choices(letters()));
    for name in ["boxes", "several", "one"] {
        form.add_value(name, "a");
    }
    form.field_readonly("boxes", true);
    form.field_disabled("several", true);
    form.fill(&HashMap::new(), Method::POST);
    for name in ["boxes", "several", "one"] {
        assert_eq!(form.fields().get(name).unwrap().value(), "a", "{name}");
    }
}

// ═══════════════════════════════════════════════════════════════
// clear_values()
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_clear_values_resets_fields() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name"));
    form.add_value("name", "Alice");
    form.clear_values();
    assert_eq!(form.fields().get("name").unwrap().value(), "");
}

#[tokio::test]
async fn test_clear_values_resets_submitted() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name"));
    form.add_value("name", "Alice");
    form.clear_values();
    // après clear, form non soumis → is_valid() synchrone retourne Ok(false) sans erreur required
    let result = form.is_valid().await;
    // le champ name n'est pas required donc Ok(true) même vide
    assert!(result.is_ok());
}

// ═══════════════════════════════════════════════════════════════
// finalize()
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_finalize_ok_on_valid_form() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name"));
    form.add_value("name", "Alice");
    assert!(form.finalize().await.is_ok());
}

// ═══════════════════════════════════════════════════════════════
// set_path_params()
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_set_path_params_is_not_read_by_cleaned() {
    use runique::forms::traits::runique_form::{FormAccess, RuniqueForm};

    struct F {
        form: Forms,
    }
    impl FormAccess for F {
        fn register_fields(form: &mut Forms) {
            form.field(&TextField::text("id"));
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

    impl RuniqueForm for F {}

    let mut f = F {
        form: Forms::new("csrf"),
    };
    F::register_fields(&mut f.form);
    let path = strmap(&[("id", "42")]);
    f.form.set_path_params(&path);
    // The path is the router's, kept for `save()`: `cleaned` gives fields only.
    assert_eq!(f.cleaned::<String>("id"), None);
    f.form.add_value("id", "7");
    assert_eq!(f.cleaned::<String>("id"), Some("7".to_string()));
}

// ═══════════════════════════════════════════════════════════════
// add_value()
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_add_value_known_field() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("email"));
    form.add_value("email", "test@example.com");
    assert_eq!(
        form.fields().get("email").unwrap().value(),
        "test@example.com"
    );
}

#[test]
fn test_add_value_unknown_field_ignored() {
    let mut form = Forms::new("csrf");
    // pas de champ "unknown" → add_value ne plante pas
    form.add_value("unknown", "ignored");
}

// ═══════════════════════════════════════════════════════════════
// database_error()
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_database_error_custom_sentence_is_not_parsed() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("username"));
    let sentence = r#"duplicate key value violates unique constraint "users_username_key""#;
    form.database_error(&DbErr::Custom(sentence.to_string()));
    assert!(form.fields().get("username").unwrap().error().is_none());
    assert_eq!(form.errors, vec![sentence.to_string()]);
}

#[test]
fn test_database_error_unique_unknown_field_adds_global_error() {
    let mut form = Forms::new("csrf");
    // Erreur UNIQUE sur un champ absent du form → erreur globale
    let err = DbErr::Custom("UNIQUE constraint failed: users_email_key".to_string());
    form.database_error(&err);
    assert!(!form.errors.is_empty());
}

#[test]
fn test_database_error_generic_adds_global_error() {
    let mut form = Forms::new("csrf");
    let err = DbErr::Custom("connexion perdue".to_string());
    form.database_error(&err);
    assert!(!form.errors.is_empty());
}

#[test]
fn test_database_error_duplicate_entry() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("email"));
    // MySQL style
    let err = DbErr::Custom("Duplicate entry 'test@example.com' for key 'email'".to_string());
    form.database_error(&err);
    // Soit erreur sur le champ, soit erreur globale — dans les deux cas !has_errors() est faux
    assert!(form.has_errors());
}

// ═══════════════════════════════════════════════════════════════
// errors() / has_errors()
// ═══════════════════════════════════════════════════════════════

#[tokio::test]
async fn test_errors_returns_map_with_failed_fields() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name").required());
    let _ = form.is_valid().await;
    let errors = form.errors();
    assert!(errors.contains_key("name"));
}

#[tokio::test]
async fn test_has_errors_false_when_valid() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name"));
    form.add_value("name", "Alice");
    let _ = form.is_valid().await;
    assert!(!form.has_errors());
}

// ═══════════════════════════════════════════════════════════════
// Sérialisation JSON
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_serialize_form_contains_fields_key() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("username"));
    form.add_value("username", "alice");
    let json = serde_json::to_value(&form).unwrap();
    assert!(json.get("fields").is_some());
}

#[tokio::test]
async fn test_serialize_form_errors_empty_when_valid() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name"));
    form.add_value("name", "Bob");
    let _ = form.is_valid().await;
    let json = serde_json::to_value(&form).unwrap();
    let errors = json.get("errors").unwrap().as_object().unwrap();
    assert!(errors.is_empty());
}

/// What a template reads in `form.fields`, whole: a key lost or renamed would
/// show nothing on the page, with no error.
#[test]
fn a_serialized_form_gives_every_key_of_its_fields() {
    let mut form = Forms::new("csrf");
    let mut username = TextField::text("username")
        .label("User name")
        .placeholder("alice")
        .required();
    username.set_html_attribute("data-x", "1");
    username.set_error("Taken".to_string());
    form.field(&username);
    form.field(&TextField::password("pwd"));
    form.add_value("username", "bob");
    form.add_value("pwd", "s3cret");

    let json = serde_json::to_value(&form).unwrap();
    let fields = json["fields"].as_object().unwrap();
    assert_eq!(fields.len(), form.fields().len());

    let choice = |choice: bool| serde_json::json!({ "choice": choice, "message": null });
    assert_eq!(
        fields["username"],
        serde_json::json!({
            "name": "username",
            "label": "User name",
            "field_type": "text",
            "component": "form.component.text",
            "value": "bob",
            "is_password": false,
            "placeholder": "alice",
            "index": form.fields().get_index_of("username"),
            "is_required": choice(true),
            "readonly": choice(false),
            "disabled": choice(false),
            "html_attributes": { "data-x": "1" },
            "meta": {},
            "error": "Taken",
        })
    );

    // A password's value never leaves; without an error the key is absent.
    let password = fields["pwd"].as_object().unwrap();
    assert_eq!(password["value"], "");
    assert_eq!(password["is_password"], true);
    assert!(!password.contains_key("error"));
    assert!(!json.to_string().contains("s3cret"));
}

// Written from cargo-mutants survivors (2026-10-07).
use runique::forms::traits::form_field::FormField as _;

#[test]
fn test_password_value_is_kept_verbatim_and_richtext_keeps_its_markup() {
    let mut pwd = TextField::password("pwd");
    pwd.set_value("a<b>c&d");
    assert_eq!(pwd.value(), "a<b>c&d", "a password is never sanitized");
    let mut rich = TextField::richtext("body");
    rich.set_value("<p>texte</p>");
    assert!(rich.value().contains("<p>"), "{}", rich.value());
}

#[tokio::test]
async fn test_plaintext_keeps_what_looks_like_markup() {
    for typed in [
        "<a:nom:123>",
        "<t:1700000000:R>",
        "<script>x</script>",
        "a & b",
        "&lt;b&gt;",
        "one\r\ntwo",
    ] {
        let mut plain = TextField::plaintext("body");
        plain.set_value(typed);
        assert_eq!(plain.value(), typed);
        assert!(plain.validate().await, "{typed}");
        assert_eq!(plain.value(), typed, "validation changes nothing in it");
    }
    let mut area = TextField::textarea("body");
    area.set_value("<b>x</b><t:1700000000:R>");
    assert!(!area.value().contains('<'), "{}", area.value());
}

#[tokio::test]
async fn test_plaintext_is_trimmed_by_validation_only() {
    let mut plain = TextField::plaintext("body");
    plain.set_value("  <b> \n");
    assert_eq!(plain.value(), "  <b> \n");
    assert!(plain.validate().await);
    assert_eq!(plain.value(), "<b>");

    // Spaces alone are an empty value, optional or not.
    plain.set_value(" \n ");
    assert!(plain.validate().await);
    assert_eq!(plain.value(), "");
    let mut required = TextField::plaintext("body").required();
    required.set_value(" \n ");
    assert!(!required.validate().await);
}

#[tokio::test]
async fn test_plaintext_length_limits() {
    for (typed, ok) in [
        ("ab", false),
        ("<b>", true),
        ("<b>ab", true),
        ("<b>abc", false),
        ("ab\r\ncd", true), // a line break counts for one, as in the browser
        ("ab\r\ncde", false),
    ] {
        let mut plain = TextField::plaintext("body")
            .min_length(3, "")
            .max_length(5, "");
        plain.set_value(typed);
        assert_eq!(plain.validate().await, ok, "{typed:?}");
    }
}

#[tokio::test]
async fn test_phone_rules() {
    for (val, ok) in [
        ("+33 6 12 34 56 78", true),
        ("06-12-34-56-78", true),
        ("(01) 23 45 67", true),
        ("06+12345678", false),      // `+` only first
        ("0612a45678", false),       // letter
        ("123456", false),           // 6 digits
        ("1234567890123456", false), // 16 digits
    ] {
        let mut f = TextField::phone("tel");
        f.set_value(val);
        assert_eq!(f.validate().await, ok, "{val}");
    }
}
