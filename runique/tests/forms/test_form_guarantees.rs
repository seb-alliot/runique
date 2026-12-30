//! Form engine guarantees, written from cargo-mutants survivors (2026-10-02):
//! each test fails when the matching check is altered, not only when the
//! form misbehaves today.
use std::{collections::HashMap, sync::Arc};

use axum::http::Method;
use runique::{
    aliases::StrMap,
    forms::{
        FormRenderer, Forms,
        fields::{
            BinaryField, BooleanField, CheckboxField, ChoiceField, DateField, DateTimeField,
            DurationField, FileField, FileSize, HoneypotField, MediaField, RadioField, TextField,
            TimeField,
        },
        traits::{
            form_field::FormField,
            runique_form::{FormAccess, RuniqueForm},
        },
    },
    prelude::ValidationForm,
};

use crate::helpers::{
    handler_req::build_handler_req,
    server::{build_engine, build_engine_with},
    tera::component,
};

/// A Tera holding `components`: the name, the parameters read, the body.
fn tera_with(components: &[(&str, &str, &str)]) -> Arc<tera::Tera> {
    let sources: Vec<(&str, String)> = components
        .iter()
        .map(|(name, params, body)| (*name, component(name, params, body)))
        .collect();
    let sources: Vec<(&str, &str)> = sources.iter().map(|(n, s)| (*n, s.as_str())).collect();
    tera(&sources)
}

fn tera(templates: &[(&str, &str)]) -> Arc<tera::Tera> {
    let mut tera = tera::Tera::default();
    for (name, body) in templates {
        tera.add_raw_template(name, body).unwrap();
    }
    Arc::new(tera)
}

fn data(pairs: &[(&str, &str)]) -> StrMap {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

// ── A form with a required field and a password ─────────────────────────────

struct NoteForm {
    form: Forms,
}

impl FormAccess for NoteForm {
    fn register_fields(form: &mut Forms) {
        form.field(&TextField::text("title").required());
        form.field(&TextField::password("secret"));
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

impl RuniqueForm for NoteForm {}

fn note_form() -> NoteForm {
    let mut form = Forms::new("csrf");
    NoteForm::register_fields(&mut form);
    NoteForm::from_form(form)
}

#[tokio::test]
async fn a_database_error_reaches_the_form() {
    let mut form = note_form();
    form.database_error(&runique::sea_orm::DbErr::Custom("boom".into()));
    assert!(form.forms().errors.iter().any(|e| e.contains("boom")));
}

// ── fill / add_value ────────────────────────────────────────────────────────

#[test]
fn fill_takes_every_field_but_a_password_on_get() {
    let mut form = note_form();
    form.forms_mut()
        .fill(&data(&[("title", "hi"), ("secret", "pw")]), Method::GET);
    assert_eq!(form.forms().fields()["title"].value(), "hi");
    assert_eq!(
        form.forms().fields()["secret"].value(),
        "",
        "a password never comes from a GET"
    );

    let mut form = note_form();
    form.forms_mut()
        .fill(&data(&[("title", "hi"), ("secret", "pw")]), Method::POST);
    assert_eq!(form.forms().fields()["secret"].value(), "pw");
}

#[test]
fn only_a_real_value_marks_the_form_submitted() {
    let mut form = note_form();
    form.forms_mut().add_value("csrf_token", "tok");
    assert!(
        !form.is_submitted(),
        "the CSRF token alone isn't a submission"
    );
    form.forms_mut().add_value("title", "  ");
    assert!(!form.is_submitted(), "blank isn't either");
    form.forms_mut().add_value("title", "hi");
    assert!(form.is_submitted());
}

// ── Database errors attributed to fields ────────────────────────────────────

fn form_with(names: &[&str]) -> Forms {
    let mut form = Forms::new("csrf");
    for name in names {
        form.field(&TextField::text(name));
    }
    form
}

fn custom(msg: &str) -> runique::sea_orm::DbErr {
    runique::sea_orm::DbErr::Custom(msg.into())
}

#[test]
fn a_custom_engine_sentence_is_not_classified() {
    for msg in [
        r#"duplicate key value violates unique constraint "users_email_key""#,
        "UNIQUE constraint failed: users.email",
        "Duplicate entry 'a@b.c' for key 'users.email'",
    ] {
        let mut form = form_with(&["email"]);
        form.database_error(&custom(msg));
        assert!(form.fields()["email"].error().is_none(), "{msg}");
        assert_eq!(form.errors, vec![msg.to_string()], "{msg}");
    }
}

#[test]
fn a_foreign_key_constraint_is_not_a_field_error() {
    let mut form = form_with(&["id"]);
    form.database_error(&custom(
        r#"duplicate key value violates unique constraint "orders_user_id_fkey""#,
    ));
    assert!(form.fields()["id"].error().is_none());
}

#[test]
fn any_other_database_error_is_global() {
    let mut form = form_with(&["email"]);
    form.database_error(&custom("connection reset"));
    assert!(form.fields()["email"].error().is_none());
    assert_eq!(form.errors.len(), 1);
}

// ── Choices, honeypot, scripts ──────────────────────────────────────────────

#[tokio::test]
async fn field_choices_turns_a_field_into_a_select_keeping_value_and_required() {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text("country").required());
    form.add_value("country", "fr");
    form.field_choices(
        "country",
        "Pays",
        vec![
            ("fr".into(), "France".into()),
            ("de".into(), "Allemagne".into()),
        ],
    );
    let field = form.field_mut("country").unwrap();
    assert_eq!(field.field_type(), "select");
    assert_eq!(field.value(), "fr");
    assert!(field.required());
    field.set_value("xx");
    assert!(!field.validate().await, "only the given choices");
}

#[test]
fn field_choices_keeps_everything_else_the_field_was_given() {
    use runique::sea_orm::sea_query::ColumnType;

    let mut form = Forms::new("csrf");
    let mut country = TextField::text("country").placeholder("pick");
    country.set_required(true, Some("needed"));
    country.set_readonly(true, Some("locked"));
    country.set_disabled(true, None);
    country.set_error("bad".to_string());
    country.set_html_attribute("data-k", "v");
    country.apply_column_type(&ColumnType::Integer);
    country.set_value("2");
    form.field(&country);
    form.field_choices("country", "Pays", vec![("2".into(), "France".into())]);

    let field = &form.fields()["country"];
    let config = field.get_field_config();
    assert_eq!(field.component_name(), "form.component.select");
    assert_eq!(config.label, "Pays");
    assert_eq!(config.placeholder, "pick");
    assert_eq!(config.is_required.message.as_deref(), Some("needed"));
    assert!(config.readonly.choice && config.disabled.choice);
    assert_eq!(config.readonly.message.as_deref(), Some("locked"));
    assert_eq!(config.error.as_deref(), Some("bad"));
    assert_eq!(config.html_attributes["data-k"], "v");
    assert!(matches!(field.column_type(), Some(ColumnType::Integer)));
    assert!(
        matches!(
            field.to_value(),
            Ok(Some(runique::sea_orm::Value::Int(Some(2))))
        ),
        "read as its column, not as text"
    );
}

#[tokio::test]
async fn field_choices_keeps_a_multiple_list_multiple() {
    let mut form = Forms::new("csrf");
    form.field(&ChoiceField::new("tags").multiple().add_choice("old", "Old"));
    form.add_value("tags", "a,b");
    form.field_choices(
        "tags",
        "Tags",
        vec![("a".into(), "A".into()), ("b".into(), "B".into())],
    );
    let field = form.field_mut("tags").unwrap();
    assert_eq!(field.field_type(), "select-multiple");
    assert_eq!(field.value(), "a,b");
    assert!(field.validate().await, "both are among the new choices");
}

#[test]
fn the_honeypot_and_the_scripts_reach_their_templates() {
    let mut form = Forms::new("csrf");
    form.set_renderer(FormRenderer::new(tera(&[
        (
            "form.internal.honeypot",
            component("form.internal.honeypot", "field", "<trap {{ field.name }}>").as_str(),
        ),
        (
            "js_files.html",
            "{{ csp_nonce }}|{{ js_files | join(sep=',') }}",
        ),
    ])));
    form.set_honeypot("hp_trap");
    form.add_js(&["app.js"]);
    form.set_csp_nonce("N0NCE");
    let json = serde_json::to_value(&form).unwrap();
    assert_eq!(json["honeypot_html"], "<trap hp_trap>");
    assert_eq!(json["rendered_js"], "N0NCE|app.js");
    assert!(!format!("{form:?}").is_empty());
}

// ── ValidationForm ──────────────────────────────────────────────────────────

struct PlainForm {
    form: Forms,
}

impl FormAccess for PlainForm {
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

impl RuniqueForm for PlainForm {}

#[tokio::test]
async fn a_get_is_never_validated_unless_the_form_opts_in() {
    let engine = build_engine().await;
    let mut query = HashMap::new();
    query.insert("q".to_string(), "rust".to_string());
    let request = build_handler_req(engine, None, query, Method::GET).await;
    let form: PlainForm = request.form("f");
    assert!(
        ValidationForm::try_form(form, &request).await.is_err(),
        "a link must not trigger a form's side effects"
    );
}

#[tokio::test]
async fn validation_form_records_a_database_error() {
    let engine = build_engine().await;
    let mut body = HashMap::new();
    body.insert("q".to_string(), "rust".to_string());
    body.insert(
        runique::forms::constants::FORM_NAME_KEY.to_string(),
        "f".to_string(),
    );
    let request = build_handler_req(engine, None, body, Method::POST).await;
    let form: PlainForm = request.form("f");
    let Ok(mut validated) = ValidationForm::try_form(form, &request).await else {
        panic!("valid POST");
    };
    validated.database_error(&custom("boom"));
    assert!(
        validated
            .into_form()
            .forms()
            .errors
            .iter()
            .any(|e| e.contains("boom"))
    );
}

// ── Field config, generic wrapper ───────────────────────────────────────────

#[test]
fn a_field_is_a_password_by_type_or_by_mark() {
    let mut text = TextField::text("api_key");
    assert!(!text.base.is_password());
    text.base.mark_password();
    assert!(text.base.is_password(), "marked");
    assert!(TextField::password("pw").base.is_password(), "by type");
}

#[test]
fn field_defaults_component_and_size() {
    let mut text = TextField::text("t");
    assert_eq!(FormField::component_name(&text), "form.component.text");
    assert_eq!(text.model_max_size(), None);
    assert!(
        text.set_max_size_bounded(runique::forms::fields::FileSize::kb(1))
            .is_err()
    );
}

#[test]
fn a_boxed_field_takes_every_setting() {
    let mut field: Box<dyn FormField> = TextField::text("t").into();
    assert_eq!(field.component_name(), "form.component.text");
    field.set_placeholder("type here");
    field.set_html_attribute("data-x", "1");
    field.set_readonly(true, None);
    field.set_disabled(true, None);
    let config = field.get_field_config();
    assert_eq!(config.placeholder, "type here");
    assert_eq!(field.to_json_attributes()["data-x"], "1");
    assert!(field.to_json_readonly()["choice"].as_bool().unwrap());
    assert!(field.to_json_disabled()["choice"].as_bool().unwrap());

    let mut bytes = runique::forms::fields::BinaryField::new("b").max_size(50);
    bytes.cap_max_size(5);
    let shown = serde_json::to_string(&bytes).unwrap();
    assert!(shown.contains(r#""max_size":5"#), "{shown}");
}

/// Validation alone decides: an error left by an earlier one, or set by the
/// code before it, doesn't outlive a value that is now valid.
#[tokio::test]
async fn an_optional_empty_field_loses_its_old_error_whatever_its_type() {
    use runique::forms::fields::{
        BinaryField, ColorField, FormNameField, HiddenField, IPAddressField, JSONField,
        NumericField, SlugField, UUIDField,
    };
    let fields: Vec<Box<dyn FormField>> = vec![
        TextField::text("f").into(),
        TextField::password("f").into(),
        NumericField::integer("f").into(),
        NumericField::decimal("f").into(),
        BooleanField::new("f").into(),
        ChoiceField::new("f").into(),
        ChoiceField::new("f").multiple().into(),
        RadioField::new("f").into(),
        CheckboxField::new("f").into(),
        DateField::new("f").into(),
        TimeField::new("f").into(),
        DateTimeField::new("f").into(),
        DurationField::new("f").into(),
        ColorField::new("f").into(),
        SlugField::new("f").into(),
        UUIDField::new("f").into(),
        JSONField::new("f").into(),
        IPAddressField::new("f").into(),
        HiddenField::new("f").into(),
        BinaryField::new("f").into(),
        FileField::any("f").into(),
        MediaField::image("f").into(),
        FormNameField::new().into(),
        HoneypotField::new("f").into(),
    ];
    for (index, mut field) in fields.into_iter().enumerate() {
        let what = format!("{index}: {}", field.component_name());
        field.set_error("old".to_string());
        assert!(field.validate().await, "{what}");
        assert_eq!(field.error(), None, "{what}");
    }
}

/// `check` answers, `validate` alone writes the error.
#[tokio::test]
async fn a_check_leaves_the_error_to_validate() {
    let mut field = TextField::email("f").required();
    let message = field.check().await.unwrap_err();
    assert_eq!(field.error(), None);
    assert!(!field.validate().await);
    assert_eq!(field.error(), Some(&message));
}

// ── Choice, radio, checkbox ─────────────────────────────────────────────────

#[tokio::test]
async fn an_empty_optional_multiple_select_is_valid() {
    let mut field = ChoiceField::new("tags").multiple().add_choice("a", "A");
    field.set_value("");
    assert!(field.validate().await);
}

#[test]
fn radio_and_checkbox_render_their_choices() {
    let t = tera_with(&[
        (
            "form.component.radio",
            "choices",
            "{% for c in choices %}{{ c.value }}={{ c.label }};{% endfor %}",
        ),
        (
            "form.component.checkbox",
            "choices",
            "{% for c in choices %}{{ c.value }}:{{ c.selected }};{% endfor %}",
        ),
    ]);
    let radio = RadioField::new("r")
        .add_choice("y", "Yes")
        .add_choice("n", "No");
    assert_eq!(radio.render(&t).unwrap(), "y=Yes;n=No;");
    let mut boxes = CheckboxField::new("c")
        .add_choice("a", "A")
        .add_choice("b", "B");
    boxes.set_value("b");
    assert_eq!(boxes.render(&t).unwrap(), "a:false;b:true;");

    let mut radio = RadioField::new("r").add_choice("y", "Yes").required();
    radio.set_value("y");
    radio.set_html_attribute("data-k", "v");
    assert_eq!(radio.to_json_value(), "y");
    assert_eq!(radio.to_json_required()["choice"], true);
    assert_eq!(radio.to_json_attributes()["data-k"], "v");
}

/// `required` on a checkbox means "must be checked" (terms, consent); a box
/// always answers, so NOT NULL needs nothing. An optional box stays valid
/// unchecked, and drops an error left from a previous submission.
#[tokio::test]
async fn an_optional_checkbox_is_valid_unchecked_and_drops_an_old_error() {
    let mut field = BooleanField::new("newsletter");
    field.set_value("false");
    field.set_error("previous".into());
    assert!(field.validate().await, "unchecked is a valid answer");
    assert!(field.error().is_none(), "the old error is cleared");
}

#[tokio::test]
async fn a_required_checkbox_must_be_checked() {
    let mut field = BooleanField::new("terms").required();
    field.set_value("false");
    assert!(!field.validate().await, "an unchecked required box");
    assert!(field.error().is_some());
    field.set_value("true");
    assert!(field.validate().await);
    assert!(field.error().is_none());
}

#[tokio::test]
async fn the_honeypot_never_fails_validation_itself() {
    let mut field = HoneypotField::new("hp");
    field.set_value("bot text");
    assert!(
        field.validate().await,
        "Request::form() rejects a filled trap, not the field"
    );
    let t = tera_with(&[("form.internal.honeypot", "field", "<{{ field.name }}>")]);
    assert_eq!(field.render(&t).unwrap(), "<hp>");
}

// ── Dates: bounds are inclusive ─────────────────────────────────────────────

#[tokio::test]
async fn date_and_time_bounds_are_inclusive() {
    use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
    let day = NaiveDate::from_ymd_opt(2026, 10, 2).unwrap();
    let mut date = DateField::new("d").min(day, "").max(day, "");
    date.set_value("2026-10-02");
    assert!(date.validate().await);

    let noon = NaiveTime::from_hms_opt(12, 0, 0).unwrap();
    let mut time = TimeField::new("t").min(noon, "").max(noon, "");
    time.set_value("12:00");
    assert!(time.validate().await);

    let at = NaiveDateTime::parse_from_str("2026-10-02T12:00", "%Y-%m-%dT%H:%M").unwrap();
    let mut dt = DateTimeField::new("dt").min(at, "").max(at, "");
    dt.set_value("2026-10-02T12:00");
    assert!(dt.validate().await);

    let mut duration = DurationField::new("dur")
        .min_seconds(60, "")
        .max_seconds(60, "");
    duration.set_value("60");
    assert!(duration.validate().await);
}

#[test]
fn date_fields_render_through_their_component() {
    let t = tera_with(&[(
        "form.component.datetime",
        "field",
        "{{ field.name }}={{ field.value }}",
    )]);
    let mut date = DateField::new("d");
    date.set_value("2026-10-02");
    assert_eq!(date.render(&t).unwrap(), "d=2026-10-02");
    let mut time = TimeField::new("t");
    time.set_value("12:00");
    assert_eq!(time.render(&t).unwrap(), "t=12:00");
    // Seconds are shown when there are some, a fraction never is.
    for (value, shown) in [
        ("12:00:00", "t=12:00"),
        ("12:00:07", "t=12:00:07"),
        ("12:00:07.123456", "t=12:00:07"),
        ("12:00:00.5", "t=12:00:00"),
    ] {
        time.set_value(value);
        assert_eq!(time.render(&t).unwrap(), shown);
    }
    let mut duration = DurationField::new("dur");
    duration.set_value("60");
    assert_eq!(duration.render(&t).unwrap(), "dur=60");
    // A fraction of a second on a whole minute keeps the seconds shown.
    let mut dt = DateTimeField::new("dt");
    dt.set_value("2026-10-02T14:30:00.5");
    assert_eq!(dt.render(&t).unwrap(), "dt=2026-10-02T14:30:00");
}

// ── Validator ───────────────────────────────────────────────────────────────

#[tokio::test]
async fn field_errors_and_global_errors_are_told_apart() {
    use runique::forms::form::validator::ValidationError;
    let mut form = form_with(&["name"]);
    form.field_mut("name").unwrap().set_required(true, None);
    assert!(matches!(
        form.is_valid().await,
        Err(ValidationError::FieldValidation(_))
    ));

    let mut form = form_with(&["name"]);
    form.add_value("name", "ok");
    form.errors.push("global".into());
    assert!(matches!(
        form.is_valid().await,
        Err(ValidationError::GlobalErrors(_))
    ));
}

// ── The `form` Tera filter ──────────────────────────────────────────────────

fn render_form(template: &str, form: serde_json::Value) -> String {
    let mut tera = tera::Tera::default();
    tera.register_filter("form", runique::templates::filters::form::FormFilter);
    tera.add_raw_template("t", template).unwrap();
    let mut ctx = tera::Context::new();
    ctx.insert("f", &form);
    tera.render("t", &ctx).unwrap()
}

fn two_field_form(honeypot: &str) -> serde_json::Value {
    serde_json::json!({
        "fields": {
            "csrf_token": { "name": "csrf_token", "index": 0 },
            "name": { "name": "name", "index": 1 },
            "email": { "name": "email", "index": 2 }
        },
        "rendered_fields": {
            "csrf_token": "<CSRF>",
            "name": "<NAME>",
            "email": "<EMAIL>"
        },
        "honeypot_html": honeypot
    })
}

#[test]
fn the_honeypot_follows_the_last_field_only() {
    let form = two_field_form("<TRAP>");
    assert_eq!(
        render_form(r#"{{ f | form(field="email") }}"#, form.clone()),
        "<EMAIL>\n<TRAP>"
    );
    assert_eq!(
        render_form(r#"{{ f | form(field="name") }}"#, form),
        "<CSRF>\n<NAME>",
        "csrf before the first"
    );
}

#[test]
fn an_empty_honeypot_adds_nothing() {
    let form = two_field_form("");
    assert_eq!(
        render_form(r#"{{ f | form(field="email") }}"#, form),
        "<EMAIL>"
    );
}

#[test]
fn the_whole_form_is_rebuilt_from_its_fields_with_the_trap() {
    let out = render_form("{{ f | form }}", two_field_form("<TRAP>"));
    assert!(
        out.contains("<NAME>") && out.contains("<EMAIL>") && out.ends_with("<TRAP>"),
        "{out}"
    );
}

// ── File fields never accept more than the server reads ─────────────────────

const MB: u64 = 1024 * 1024;

/// One file field declared at 10 MB.
struct DocForm {
    form: Forms,
}

impl FormAccess for DocForm {
    fn register_fields(form: &mut Forms) {
        form.field(&FileField::any("doc").max_size(FileSize::mb(10)));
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

impl RuniqueForm for DocForm {}

/// The limit (bytes) the `doc` field of a form from `request.form` keeps, as
/// its template reads it, with the server's limits set to `max_upload_mb` /
/// `max_body_mb` and an optional `form.max_size` from the handler.
async fn doc_limit(max_upload_mb: u64, max_body_mb: u64, handler_size: Option<FileSize>) -> u64 {
    let mut form = doc_form(max_upload_mb, max_body_mb).await;
    if let Some(size) = handler_size {
        form.max_size("doc", size).unwrap();
    }
    field_limit(&form, "doc")
}

/// `DocForm` from `request.form`, on a server with these limits.
async fn doc_form(max_upload_mb: u64, max_body_mb: u64) -> DocForm {
    let engine = build_engine_with(|e| {
        let limits = &mut Arc::make_mut(&mut e.config).server.request_size;
        limits.uploaded_file_mb = max_upload_mb;
        limits.whole_request_mb = max_body_mb;
    })
    .await;
    let request = build_handler_req(engine, None, HashMap::new(), Method::GET).await;
    request.form("d")
}

/// The limit (bytes) the template of the field `name` reads.
fn field_limit(form: &DocForm, name: &str) -> u64 {
    let tera = tera_with(&[("form.component.file", "max_size", "{{ max_size }}")]);
    form.forms()
        .fields()
        .get(name)
        .unwrap()
        .render(&tera)
        .unwrap()
        .parse()
        .unwrap()
}

#[tokio::test]
async fn a_file_field_above_the_server_limit_is_brought_down_to_it() {
    assert_eq!(
        doc_limit(5, 5, None).await,
        5 * MB,
        "10 MB field, 5 MB server"
    );
}

#[tokio::test]
async fn a_file_field_under_or_at_the_server_limit_keeps_its_own() {
    assert_eq!(doc_limit(100, 100, None).await, 10 * MB, "under");
    assert_eq!(doc_limit(10, 10, None).await, 10 * MB, "at the limit");
    assert_eq!(doc_limit(11, 11, None).await, 10 * MB, "one MB over");
}

// The cap is the lower of the two server limits, whichever it is.
#[tokio::test]
async fn the_cap_is_the_lower_of_the_per_file_and_request_limits() {
    assert_eq!(doc_limit(20, 5, None).await, 5 * MB, "the request is lower");
    assert_eq!(doc_limit(5, 20, None).await, 5 * MB, "the file is lower");
}

// A handler's `form.max_size` can lower the field, never raise it past the server.
#[tokio::test]
async fn a_handler_override_is_held_to_the_server_limit_too() {
    assert_eq!(
        doc_limit(5, 5, Some(FileSize::mb(8))).await,
        5 * MB,
        "raised past the server: brought back"
    );
    assert_eq!(
        doc_limit(5, 5, Some(FileSize::mb(3))).await,
        3 * MB,
        "under the server: kept"
    );
    assert_eq!(
        doc_limit(5, 5, Some(FileSize::mb(5))).await,
        5 * MB,
        "at the server limit: kept"
    );
}

// A handler adds and replaces fields after `request.form`: same cap for them.
#[tokio::test]
async fn a_field_added_or_replaced_by_a_handler_is_held_to_the_server_limit() {
    let mut form = doc_form(5, 5).await;
    let forms = form.forms_mut();
    let ten_mb = FileSize::mb(10);
    forms.field(&FileField::any("doc").max_size(FileSize::mb(20)));
    forms.field(&FileField::any("file").max_size(ten_mb));
    forms.field(&MediaField::image("image").max_size(ten_mb));
    forms.field(&BinaryField::new("binary").max_size(ten_mb.as_bytes()));
    forms.field_boxed(BinaryField::new("unlimited").into());
    forms.field_boxed(FileField::any("small").max_size(FileSize::mb(3)).into());

    for name in ["doc", "file", "image", "binary", "unlimited"] {
        assert_eq!(field_limit(&form, name), 5 * MB, "{name}");
    }
    assert_eq!(
        field_limit(&form, "small"),
        3 * MB,
        "under the server: kept"
    );
}
