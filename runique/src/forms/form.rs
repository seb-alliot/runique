//! `Forms`: main form container (fields, validation, rendering, CSRF management).
use std::{borrow::Cow, future::Future, sync::Arc};

use axum::http::Method;
use indexmap::IndexMap;
use sea_orm::{DatabaseTransaction, DbErr};
use serde::{
    Serialize,
    ser::{SerializeStruct, Serializer},
};
use serde_json::{Map, Value, json};

use crate::{
    auth::current_user::CurrentUser,
    component::form::{Field, FieldKey},
    forms::{
        constants::FORM_NAME_KEY,
        data::save::row_param,
        fields::{ChoiceField, FileSize, FormNameField, HiddenField, HoneypotField},
        generic::GenericField,
        renderer::FormRenderer,
        traits::form_field::{FieldAccess, FormField},
        validator::{FormValidator, ValidationError},
    },
    http::Request,
    log::TraceResult,
    security::{constants::CSRF_TOKEN_KEY, escape::html_escape},
    translation::{t, tf},
    utils::aliases::{FieldsMap, JsonMap, StrMap},
};

/// What a browser means by not sending `field` in a POST: a single box is
/// unchecked, a group or a multiple list has nothing chosen. `None` for a
/// field a browser always sends.
fn unsent_value(field: &dyn FormField) -> Option<&'static str> {
    match field.field_type() {
        "select-multiple" => Some(""),
        "checkbox" | "radio" => match field.get_field_config().component {
            FieldKey::Open(Field::Checkbox | Field::Radio) => Some(""),
            _ => Some("false"),
        },
        _ => None,
    }
}

/// How `save` may write: freely, or only through the gate, as `user`.
#[derive(Clone, Debug, Default)]
pub(crate) enum SaveMode {
    #[default]
    Open,
    Gated {
        user: Arc<CurrentUser>,
    },
}

/// Container of form fields with validation and HTML rendering
///
#[doc = include_str!("../../doc-tests/form/form_manual.md")]
#[derive(Clone)]
pub struct Forms {
    /// Private: a field enters the form through `insert_field`, which gives it
    /// what the others have, and the CSRF token can't be taken out. Read with
    /// `fields`, changed with `field_mut` and `fields_mut`.
    fields: FieldsMap,
    pub errors: Vec<String>,
    pub session_csrf_token: String,
    renderer: Option<FormRenderer>,
    submitted: bool,
    validated: bool,
    pub(crate) path_params: StrMap,
    /// Set to true by anti-bot middleware when honeypot field was filled.
    pub(crate) force_invalid: bool,
    /// Honeypot field name injected by anti-bot middleware (for rendering).
    pub(crate) honeypot_field_name: Option<String>,
    /// Set by `req.form()` from the request's constraint.
    pub(crate) save_mode: SaveMode,
    /// The name `try_form` gave the form: `save` looks for its key under
    /// `{<name>_<pk>}` in the URL, and nowhere else.
    pub(crate) name: Option<&'static str>,
    /// The primary key's fields, when the key is given with the row: asked for
    /// on create, shown locked on the form of a row that exists.
    pub(crate) given_key: Vec<String>,
    /// Values `add_value` gave to names that are not fields: `save` writes the
    /// ones naming a column of the entity, never filled from the request.
    pub(crate) code_values: StrMap,
    /// The largest file the server reads (bytes), set by `req.form()`: no
    /// file field may accept more, even raised by `field_max_size`.
    pub(crate) server_upload_cap: Option<u64>,
    /// The request's CSP nonce, for the fields added after `set_csp_nonce`.
    csp_nonce: Option<String>,
}

/// `write` runs the form's writes in a transaction it hands back uncommitted;
/// the files move in between, then the commit. A refused write leaves them in
/// staging, where the request's end removes them: only a failing commit has a
/// published file to take back. Uncommitted, the row is seen by no one, so no
/// reader meets it before its file is in place.
pub(crate) async fn write_with_uploads(
    forms: &mut Forms,
    write: impl Future<Output = Result<DatabaseTransaction, DbErr>>,
) -> Result<(), DbErr> {
    write_replacing_uploads(forms, async { Ok((write.await?, ReplacedFiles::new())) }).await
}

/// What an update's text columns held before it wrote a new value: the
/// field's name, the value replaced.
pub(crate) type ReplacedFiles = Vec<(String, String)>;

/// `write_with_uploads` for an update: `write` also hands back what the row
/// held in the columns it changes, so a file field declared with `.replace()`
/// knows which stored file its upload takes the place of. A request builds
/// its form empty and fills it with the upload: the row alone knows.
pub(crate) async fn write_replacing_uploads(
    forms: &mut Forms,
    write: impl Future<Output = Result<(DatabaseTransaction, ReplacedFiles), DbErr>>,
) -> Result<(), DbErr> {
    let result = async {
        let (txn, replaced) = write.await?;
        for (name, stored) in &replaced {
            if let Some(field) = forms.fields.get_mut(name) {
                field.replaced_file(stored);
            }
        }
        forms.publish_uploads().await.map_err(DbErr::Custom)?;
        txn.commit().await
    }
    .await;
    match result {
        Ok(()) => {
            forms.complete_uploads().await;
            Ok(())
        }
        Err(error) => {
            forms.rollback_uploads().await;
            Err(error)
        }
    }
}

impl std::fmt::Debug for Forms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Forms")
            .field("fields_count", &self.fields.len())
            .field("has_renderer", &self.renderer.is_some())
            .field("errors", &self.errors)
            .finish()
    }
}

impl Serialize for Forms {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("Forms", 9)?;

        state.serialize_field("errors", &self.errors())?;
        state.serialize_field("form_errors", &self.errors)?;

        let js_files = self
            .renderer
            .as_ref()
            .map(|r| r.js_files.as_slice())
            .unwrap_or_default();
        state.serialize_field("js_files", js_files)?;

        // Pre-rendered <script> block (real CSP nonce + resolved static URLs) from
        // the canonical `js.html` template. The per-field form filter reuses this
        // instead of re-emitting raw `{% csp %}` / `{% static %}` tags, which the
        // load-time preprocessor never sees and `| safe` would ship verbatim.
        let js = self.renderer.as_ref().map(|r| r.render_js());
        let rendered_js = match &js {
            Some(Ok(script)) => script.as_str(),
            _ => "",
        };
        state.serialize_field("rendered_js", rendered_js)?;

        // Each field is rendered once, for the full form and for its own tag.
        let pieces: Vec<Result<String, String>> = match &self.renderer {
            Some(renderer) => self
                .fields
                .values()
                .map(|field| renderer.render_field(field.as_ref()))
                .collect(),
            None => Vec::new(),
        };
        let full_form = match (&self.renderer, &js) {
            (Some(renderer), Some(js)) => {
                let rendered = pieces.iter().map(|piece| match piece {
                    Ok(html) => Ok(Cow::Borrowed(html.as_str())),
                    Err(e) => Err(Cow::Borrowed(e.as_str())),
                });
                renderer.assemble(&self.fields, &self.errors, rendered, || {
                    js.as_deref().map(Cow::Borrowed).map_err(Clone::clone)
                })
            }
            _ => self.render(),
        };
        let rendered_html = match full_form {
            Ok(h) => h,
            Err(e) => {
                if let Some(level) = crate::log::log_level!(forms.render) {
                    crate::runique_log!(level, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::FORM_RENDER_FAILED));
                }
                format!("<p style='color:red'>Render error: {}</p>", html_escape(&e))
            }
        };
        state.serialize_field("html", &rendered_html)?;

        // A failed field is shown in its place, like a failed full render:
        // dropped, it would vanish from the page (a missing form name
        // then fails every submission with no trace on screen).
        let rendered_fields: StrMap = self
                .fields
                .keys()
                .zip(pieces)
                .map(|(name, piece)| {
                    let html = piece.unwrap_or_else(|e| {
                        if let Some(level) = crate::log::log_level!(forms.render)
                        {
                            crate::runique_log!(level, field = %name, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::FIELD_RENDER_FAILED));
                        }
                        format!("<p style='color:red'>Render error: {}</p>", html_escape(&e))
                    });
                    (name.clone(), html)
                })
                .collect();
        state.serialize_field("rendered_fields", &rendered_fields)?;

        let fields_data: JsonMap = self
            .fields
            .iter()
            .enumerate()
            .map(|(index, (name, field))| {
                let mut field_map = Map::new();
                field_map.insert("name".to_string(), json!(name));
                field_map.insert("label".to_string(), json!(field.label()));
                field_map.insert("field_type".to_string(), json!(field.field_type()));
                field_map.insert("component".to_string(), json!(field.component_name()));
                // A sensitive field's value never leaves, not even in a template
                // context: `form_fields` is inserted as is in the create/edit
                // pages, and nothing guarantees a user template won't
                // display it.
                let is_password = field.is_password();
                field_map.insert(
                    "value".to_string(),
                    if is_password {
                        json!("")
                    } else {
                        json!(field.value())
                    },
                );
                field_map.insert("is_password".to_string(), json!(is_password));
                field_map.insert("placeholder".to_string(), json!(field.placeholder()));
                field_map.insert("index".to_string(), json!(index));
                field_map.insert("is_required".to_string(), field.to_json_required());
                field_map.insert("readonly".to_string(), field.to_json_readonly());
                field_map.insert("disabled".to_string(), field.to_json_disabled());
                field_map.insert("html_attributes".to_string(), field.to_json_attributes());
                field_map.insert("meta".to_string(), field.to_json_meta());
                if let Some(err) = field.error() {
                    field_map.insert("error".to_string(), json!(err));
                }
                (name.clone(), Value::Object(field_map))
            })
            .collect();

        state.serialize_field("fields", &fields_data)?;

        let honeypot_html = match (&self.honeypot_field_name, &self.renderer) {
            (Some(name), Some(renderer)) => {
                let hp = HoneypotField::new(name);
                renderer.render_field(&hp).trace_or_default(
                    crate::log::log_level!(forms.render),
                    runique_i18n::keys::framework::forms::log::HONEYPOT_RENDER,
                )
            }
            _ => String::new(),
        };
        state.serialize_field("honeypot_html", &honeypot_html)?;

        state.end()
    }
}

// ============================================================================
// BUILD & CONFIGURATION
// ============================================================================
use std::cell::Cell;
const MAX_VALIDATION_DEPTH: usize = 10;

// Task-local, not thread-local: `validate_fields` now awaits (`FormField::validate`
// is async), so recursion (a custom `FormField` re-entering `Forms::validate`) spans
// suspension points. A `thread_local!` cell can be incremented on one worker thread
// and, after the task resumes on a different one post-`.await`, decremented on that
// other thread's own counter — corrupting an unrelated task's depth. `task_local!`
// follows the task itself across worker-thread migrations instead.
tokio::task_local! {
    static VALIDATION_DEPTH: Cell<usize>;
}
impl Forms {
    async fn validate(fields: &mut FieldsMap, errors: &[String]) -> Result<bool, ValidationError> {
        if VALIDATION_DEPTH.try_with(|_| ()).is_ok() {
            // Re-entrant call within the same task's already-established scope.
            let current = VALIDATION_DEPTH.with(Cell::get);
            if current > MAX_VALIDATION_DEPTH {
                return Err(ValidationError::StackOverflow);
            }
            VALIDATION_DEPTH.with(|d| d.set(current + 1));
            let result = FormValidator::validate_fields(fields, errors).await;
            VALIDATION_DEPTH.with(|d| d.set(current));
            result
        } else {
            // First entry on this task: open the scope at depth 1.
            VALIDATION_DEPTH
                .scope(Cell::new(1), FormValidator::validate_fields(fields, errors))
                .await
        }
    }

    /// Creates a `Forms` container pre-loaded with a CSRF hidden field set to `csrf_token`.
    /// The CSRF token is validated upstream by the Prisme pipeline; `set_expected_value` is not called here.
    pub fn new(csrf_token: &str) -> Self {
        let mut fields: FieldsMap = IndexMap::new();
        // The form's name comes first, CSRF second — CSRF must still precede
        // any file field (the multipart upload gate checks it before writing).
        fields.insert(
            FORM_NAME_KEY.to_string(),
            Box::new(FormNameField::new()) as Box<dyn FormField>,
        );
        let mut csrf_field = HiddenField::new_csrf();
        csrf_field.set_value(csrf_token);
        // CSRF is already validated upstream by the Prisme pipeline (extractor::check_csrf).
        // set_expected_value is not called here: masked tokens are different on
        // each request (random mask), ct_eq would systematically fail and block
        // is_valid() on all forms.

        fields.insert(
            CSRF_TOKEN_KEY.to_string(),
            Box::new(csrf_field) as Box<dyn FormField>,
        );

        Self {
            fields,
            errors: Vec::new(),
            session_csrf_token: csrf_token.to_string(),
            renderer: None,
            submitted: false,
            validated: false,
            path_params: StrMap::new(),
            force_invalid: false,
            honeypot_field_name: None,
            save_mode: SaveMode::Open,
            name: None,
            given_key: Vec::new(),
            code_values: StrMap::new(),
            server_upload_cap: None,
            csp_nonce: None,
        }
    }

    /// Lowers every file field to `bytes`, the largest file the server reads:
    /// a field allowing more would promise a size the request never brings
    /// (cut before `validate`), and show it in its hint.
    pub(crate) fn cap_uploads_to_server(&mut self, bytes: u64) {
        self.server_upload_cap = Some(bytes);
        for field in self.fields.values_mut() {
            field.cap_max_size(bytes);
        }
    }

    /// Sets the form's name (its `FORM_NAME_KEY` hidden field) and gives it to
    /// every field, which prefixes its HTML `id` with it. A field added later
    /// gets it too (`insert_field`).
    pub(crate) fn set_name(&mut self, name: &'static str) {
        self.name = Some(name);
        for (key, field) in self.fields.iter_mut() {
            if key == FORM_NAME_KEY {
                field.set_value(name);
            }
            field.get_field_config_mut().form_name = Some(name);
        }
    }

    /// Registers the honeypot field name injected by the anti-bot middleware.
    pub fn set_honeypot(&mut self, name: &str) {
        self.honeypot_field_name = Some(name.to_string());
    }

    /// Gives the form the route's path parameters: `save()` and `delete()`
    /// read the row they point at there (`{<name>_<pk>}`).
    pub fn set_path_params(&mut self, path: &StrMap) {
        self.path_params.clone_from(path);
        self.lock_given_key();
    }

    /// `name` is a field of the primary key, given with the row. Written by
    /// `model!` and `#[form]` for a model whose `belongs_to` goes through its
    /// key, or whose key is made of several fields.
    #[doc(hidden)]
    pub fn given_key(&mut self, name: &str) {
        if !self.given_key.iter().any(|key| key == name) {
            self.given_key.push(name.to_string());
        }
    }

    /// The URL names the row: its key is that one, shown and never read from
    /// the request.
    pub(crate) fn lock_given_key(&mut self) {
        let Some(name) = self.name else {
            return;
        };
        for key in &self.given_key {
            if let Some(row) = self.path_params.get(&row_param(name, key))
                && let Some(field) = self.fields.get_mut(key)
            {
                field.set_value(row);
                field.set_readonly(true, None);
            }
        }
    }

    /// Attaches the Tera-based HTML renderer. Required for `form.html` in templates.
    pub fn set_renderer(&mut self, renderer: FormRenderer) {
        self.renderer = Some(renderer);
    }

    /// Passes the CSP nonce to the renderer and to every field, so script tags
    /// carry the correct `nonce` attribute. A field added later gets it too.
    pub fn set_csp_nonce(&mut self, nonce: &str) {
        self.csp_nonce = Some(nonce.to_string());
        for field in self.fields.values_mut() {
            field.get_field_config_mut().csp_nonce = Some(nonce.to_string());
        }
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_nonce(nonce);
        }
    }

    /// Appends JavaScript file paths to the renderer's `js_files` list (injected via `form.js_files`).
    pub fn add_js(&mut self, files: &[&str]) {
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.add_js(files);
        }
    }

    /// The form's fields by name, in display order, read only. A field is added
    /// with [`field`](Forms::field), [`field_generic`](Forms::field_generic) or
    /// [`field_choices`](Forms::field_choices), and changed with
    /// [`field_mut`](Forms::field_mut).
    pub fn fields(&self) -> &FieldsMap {
        &self.fields
    }

    /// The registered field `name`, to change it in place. `None` if the form
    /// has no such field: this never adds one.
    pub fn field_mut(&mut self, name: &str) -> Option<&mut Box<dyn FormField>> {
        self.fields.get_mut(name)
    }

    /// Every registered field with its name, in display order, to change them in
    /// place. No field can be added or removed through it.
    pub fn fields_mut(&mut self) -> impl Iterator<Item = (&String, &mut Box<dyn FormField>)> {
        self.fields.iter_mut()
    }

    /// Drops the fields `kept` refuses. The CSRF token and the form's name are
    /// never asked about: they stay.
    #[cfg(feature = "admin")]
    pub(crate) fn keep_fields(&mut self, kept: impl Fn(&str) -> bool) {
        self.fields
            .retain(|name, _| name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY || kept(name));
    }

    /// Puts the fields in the order of `position`. The form's name and the CSRF
    /// token stay first, before any file field (see [`Forms::new`]), then the
    /// fields without a position, then the others.
    #[cfg(feature = "admin")]
    pub(crate) fn order_fields(&mut self, position: impl Fn(&str) -> Option<usize>) {
        let rank = |name: &str| {
            let internal = name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY;
            (!internal, position(name))
        };
        self.fields.sort_by(|a, _, b, _| rank(a).cmp(&rank(b)));
    }

    /// Adds `field` under its name, or replaces the one there, and gives it what
    /// the form already gave the others: its name, the CSP nonce and the largest
    /// file the server reads.
    fn insert_field(&mut self, mut field: GenericField) {
        if let Some(cap) = self.server_upload_cap {
            field.cap_max_size(cap);
        }
        let config = field.get_field_config_mut();
        if self.name.is_some() {
            config.form_name = self.name;
        }
        if self.csp_nonce.is_some() {
            config.csp_nonce.clone_from(&self.csp_nonce);
        }
        self.fields
            .insert(field.name().to_string(), Box::new(field));
    }

    /// Registers a pre-built `GenericField`. Prefer [`field`](Forms::field) for typed fields.
    pub fn field_generic(&mut self, field: GenericField) {
        self.insert_field(field);
    }

    /// Replaces a field with a `ChoiceField` populated with the given options.
    /// Everything else the field was given stays: its value (which pre-selects
    /// the matching option), required flag, placeholder, readonly or disabled
    /// state, error, HTML attributes, column. A multiple list stays multiple.
    pub fn field_choices(&mut self, name: &str, label: &str, choices: Vec<(String, String)>) {
        let mut cf = ChoiceField::new(name);
        for (val, lbl) in choices {
            cf = cf.add_choice(&val, &lbl);
        }
        if let Some(replaced) = self.fields.get(name) {
            if replaced.field_type() == "select-multiple" {
                cf = cf.multiple();
            }
            let mut base = replaced.get_field_config().clone();
            base.name = cf.base.name;
            base.type_field = cf.base.type_field;
            base.component = cf.base.component;
            cf.base = base;
            let value = cf.base.value.clone();
            cf.set_value(&value);
        }
        self.insert_field(cf.label(label).into());
    }

    /// Registers a typed field (e.g. `TextField`, `NumericField`, `FileField`, …).
    /// Called inside `FormAccess::register_fields`.
    pub fn field<T>(&mut self, field_template: &T)
    where
        T: FormField + Clone + Into<GenericField> + 'static,
    {
        let generic_instance: GenericField = field_template.clone().into();
        if let Some(level) = crate::log::log_level!(forms.field) {
            crate::runique_log!(
                level,
                field = %generic_instance.name(),
                kind = %generic_instance.field_type(),
                required = generic_instance.required(),
                "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::FIELD_REGISTERED));
        }
        self.insert_field(generic_instance);
    }

    /// Fills the form fields from a data map.
    /// If allow_password is false, password fields are ignored (GET security).
    /// In PATCH mode (admin edit), password fields have their required constraint
    /// relaxed: empty value = keep existing (NotSet DB side).
    pub fn fill(&mut self, data: &StrMap, method: Method) {
        let allow_password = matches!(method, Method::POST | Method::PUT | Method::PATCH);
        let is_edit = matches!(method, Method::PATCH | Method::PUT);
        let mut has_data = false;
        for (key, field) in self.fields.iter_mut() {
            // The form's name is set by `try_form`, never by the request: filled
            // from the body, the form a POST wasn't meant for would carry the
            // sender's name and pass for it on the next submission.
            if key == FORM_NAME_KEY {
                continue;
            }
            // Readonly or disabled: the value set by code stays. A readonly field
            // is still sent by the browser, so a visitor could change it; it is
            // never written, and now never read through `cleaned` either.
            if field.is_locked() {
                continue;
            }
            // `is_password()` rather than `field_type() == "password"`: a field holding
            // a secret without being a password type (API key, token) thus gets
            // the same skip on GET and the same relaxed constraint on edit.
            let is_password = field.is_password();
            if is_password && !allow_password {
                continue;
            }
            if is_password && is_edit {
                field.set_required(false, None);
            }
            if let Some(value) = data.get(field.name()) {
                if !value.trim().is_empty() {
                    has_data = true;
                }
                if let Some(level) = crate::log::log_level!(forms.set_value) {
                    if is_password {
                        crate::runique_log!(level, field = %field.name(), "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::SET_VALUE_HIDDEN));
                    } else if key == CSRF_TOKEN_KEY {
                        // A secret, not something typed: whether it was accepted
                        // is what matters, and `middleware.csrf` says it.
                        crate::runique_log!(
                            level,
                            field = %field.name(),
                            "{}", crate::translation::t(runique_i18n::keys::framework::csrf::log::SET_VALUE)
                        );
                    } else {
                        crate::runique_log!(level, field = %field.name(), value = %value, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::SET_VALUE));
                    }
                }
                field.set_submitted_value(value);
            }
        }
        // Normalizes what a browser leaves out of a POST: a box with default=true
        // would keep its "true" even when unchecked, a multiple list its initial
        // choices even when all are removed.
        if allow_password {
            for field in self.fields.values_mut() {
                if let Some(value) = unsent_value(field.as_ref())
                    && !field.is_locked()
                    && !data.contains_key(field.name())
                {
                    if let Some(level) = crate::log::log_level!(forms.set_value) {
                        let message = if value.is_empty() {
                            runique_i18n::keys::framework::forms::log::SET_VALUE
                        } else {
                            runique_i18n::keys::framework::forms::log::SET_VALUE_CHECKBOX_ABSENT_FALSE
                        };
                        crate::runique_log!(level, field = %field.name(), value, "{}", crate::translation::t(message));
                    }
                    field.set_value(value);
                }
            }
        }

        // A POST/PUT/PATCH is always a submission, even if all fields are empty.
        // A GET with query params is only "submitted" if at least one param is non-empty.
        self.submitted = allow_password || has_data;
    }

    // ── Field display overrides ──────────────────────────────────────────────

    /// Overrides the label of a registered field by name.
    pub fn field_label(&mut self, name: &str, label: &str) -> &mut Self {
        if let Some(f) = self.fields.get_mut(name) {
            f.set_label(label);
        }
        self
    }

    /// Overrides the placeholder of a registered field by name.
    pub fn field_placeholder(&mut self, name: &str, placeholder: &str) -> &mut Self {
        if let Some(f) = self.fields.get_mut(name) {
            f.set_placeholder(placeholder);
        }
        self
    }

    /// Overrides the required constraint of a registered field by name.
    pub fn field_required(&mut self, name: &str, required: bool) -> &mut Self {
        if let Some(f) = self.fields.get_mut(name) {
            f.set_required(required, None);
        }
        self
    }

    /// Sets a registered field as read-only by name.
    pub fn field_readonly(&mut self, name: &str, readonly: bool) -> &mut Self {
        if let Some(f) = self.fields.get_mut(name) {
            f.set_readonly(readonly, None);
        }
        self
    }

    /// Sets a registered field as disabled by name.
    pub fn field_disabled(&mut self, name: &str, disabled: bool) -> &mut Self {
        if let Some(f) = self.fields.get_mut(name) {
            f.set_disabled(disabled, None);
        }
        self
    }

    /// Sets an arbitrary HTML attribute on a registered field by name.
    pub fn field_attr(&mut self, name: &str, key: &str, value: &str) -> &mut Self {
        if let Some(f) = self.fields.get_mut(name) {
            f.set_html_attribute(key, value);
        }
        self
    }

    /// Overrides max_size for a file field. Returns Err if it exceeds the model ceiling.
    pub fn field_max_size(&mut self, name: &str, size: FileSize) -> Result<&mut Self, String> {
        if let Some(f) = self.fields.get_mut(name) {
            f.set_max_size_bounded(size)?;
            if let Some(cap) = self.server_upload_cap {
                f.cap_max_size(cap);
            }
        }
        Ok(self)
    }

    /// Forces a value on a named field, bypassing `fill()`.
    /// Also marks the form as submitted if the value is non-empty.
    /// Use this for fields skipped by `fill()` (e.g. password hash pre-computed before POST parsing).
    /// A password hash set here is kept as is when the configured algorithm
    /// recognizes it ([`PasswordHasher::is_hash`](crate::security::password::PasswordHasher::is_hash));
    /// any other value is hashed by `finalize` in `Auto`.
    ///
    /// A name that is no field is kept for `save`: it writes the value when the
    /// name is a column of the entity (an author, the row a comment belongs
    /// to), and ignores it otherwise. Not being a field, the visitor can never
    /// send it.
    pub fn add_value(&mut self, name: &str, value: &str) {
        if let Some(field) = self.fields.get_mut(name) {
            field.set_value(value);
            if !value.trim().is_empty() && name != CSRF_TOKEN_KEY && name != FORM_NAME_KEY {
                self.submitted = true;
            }
        } else {
            self.code_values.insert(name.to_string(), value.to_string());
        }
    }

    /// Fills the fields from a saved row, a `Model` or its JSON: each field takes
    /// the value of the column of its name. The counterpart of
    /// [`fill`](Forms::fill), which reads the request. A project goes through
    /// [`from_model`](crate::forms::RuniqueForm::from_model).
    ///
    /// Left as they are: a field whose column is NULL or not in `model`, a
    /// password field, the CSRF token and the form's name. A column that is no
    /// field is ignored. The form doesn't count as submitted.
    pub(crate) fn fill_from_model(&mut self, model: &impl Serialize) {
        let Some(Value::Object(row)) = serde_json::to_value(model).trace(
            crate::log::log_level!(forms.set_value),
            runique_i18n::keys::framework::forms::log::CLEANED_CONVERSION_FAILED,
        ) else {
            return;
        };
        for (name, field) in self.fields.iter_mut() {
            if name == CSRF_TOKEN_KEY || name == FORM_NAME_KEY || field.is_password() {
                continue;
            }
            if let Some(stored) = row.get(name) {
                field.set_stored_value(stored);
            }
        }
    }

    /// Clears all field values (except CSRF and the form's name).
    /// To be called after reading cleaned data, before a redirect.
    pub fn clear_values(&mut self) {
        for (name, field) in self.fields.iter_mut() {
            if name != CSRF_TOKEN_KEY && name != FORM_NAME_KEY {
                field.set_value("");
            }
        }
        self.code_values.clear();
        self.submitted = false;
        self.validated = false;
    }

    /// Runs each field's preparation step (e.g. preparing an upload's relative
    /// path, hashing a password) in registration order. File uploads remain
    /// staged until `publish_uploads` is called.
    pub async fn finalize(&mut self) -> Result<(), String> {
        let log_finalize = crate::log::log_level!(forms.finalize);
        for (name, field) in self.fields.iter_mut() {
            match field.finalize().await {
                Ok(()) => {
                    if let Some(level) = log_finalize {
                        crate::runique_log!(level, field = %name, kind = %field.field_type(), "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::FINALIZE_OK));
                    }
                }
                Err(e) => {
                    if let Some(level) = log_finalize {
                        crate::runique_log!(level, field = %name, kind = %field.field_type(), error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::forms::log::FINALIZE_ERROR));
                    }
                    return Err(tf(
                        runique_i18n::keys::framework::forms::error::FINALIZE,
                        &[name, &e],
                    ));
                }
            }
        }
        Ok(())
    }

    /// Moves staged uploads to their destination. If one fails, those already
    /// moved are taken back.
    ///
    /// `ValidationForm::save` calls it between its write and its commit. A
    /// form without a model, or a custom save, calls it itself: inside the
    /// transaction after the write and before the commit, then
    /// `complete_uploads` once committed, or `rollback_uploads` if the commit
    /// fails.
    pub async fn publish_uploads(&mut self) -> Result<(), String> {
        let mut failure = None;
        for field in self.fields.values_mut() {
            if let Err(error) = field.publish_uploads().await {
                failure = Some(error);
                break;
            }
        }
        if let Some(error) = failure {
            self.rollback_uploads().await;
            return Err(error);
        }
        Ok(())
    }

    /// Whether a field of the form is saving an upload and removes the stored
    /// file it replaces: an update then reads what the row held.
    pub(crate) fn awaits_replaced_file(&self) -> bool {
        self.fields
            .values()
            .any(|field| field.awaits_replaced_file())
    }

    /// The fields the request sent a time to, for `keep_fractions`: an update
    /// then reads what the row held.
    pub(crate) fn sent_to_the_second(&self) -> Vec<String> {
        self.fields
            .iter()
            .filter(|(_, field)| field.sent_to_the_second())
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Takes back the files `publish_uploads` moved, for a write that did not
    /// succeed, and restores each field's previous value.
    pub async fn rollback_uploads(&mut self) {
        for field in self.fields.values_mut() {
            field.rollback_uploads().await;
        }
    }

    /// Forgets the pending uploads once the write is committed. The file a new
    /// one replaced stays on disk, removing it is the developer's call, unless
    /// the field was declared with `.replace()`.
    pub async fn complete_uploads(&mut self) {
        for field in self.fields.values_mut() {
            field.complete_uploads().await;
        }
    }
}

// ============================================================================
// VALIDATION (delegated to validator)
// ============================================================================

impl Forms {
    /// Runs all field validators in order.
    /// Returns `Ok(false)` if the form was force-invalidated (honeypot).
    /// Used internally by [`RuniqueForm::is_valid`](crate::forms::traits::runique_form::RuniqueForm::is_valid).
    pub async fn is_valid(&mut self) -> Result<bool, ValidationError> {
        if self.force_invalid {
            return Ok(false);
        }
        self.validated = true;
        Self::validate(&mut self.fields, &self.errors).await
    }
    /// Returns `true` if any field or form-level error is present.
    pub fn has_errors(&self) -> bool {
        FormValidator::has_errors(&self.fields, &self.errors)
    }

    /// Returns true if save() is allowed: is_valid() was called and passed, no force_invalid.
    pub(crate) fn is_save_allowed(&self) -> bool {
        !self.force_invalid && self.validated && !self.has_errors()
    }

    /// Collects all current field and global errors into a map keyed by field
    /// name, with a `"global"` entry for form-level errors (see
    /// [`FormValidator::collect_errors`]).
    pub fn errors(&self) -> StrMap {
        FormValidator::collect_errors(&self.fields, &self.errors)
    }
}

// ============================================================================
// RENDERING (delegated to renderer)
// ============================================================================

impl Forms {
    /// Renders the form to HTML via the attached renderer. Fails if no
    /// renderer was attached with [`Forms::set_renderer`].
    pub fn render(&self) -> Result<String, String> {
        self.renderer
            .as_ref()
            .ok_or_else(|| {
                t(runique_i18n::keys::framework::forms::error::TERA_NOT_CONFIGURED).into_owned()
            })?
            .render(&self.fields, &self.errors)
    }
}

// ============================================================================
// DATA EXTRACTION (Pure business logic)
// ============================================================================

impl Forms {
    pub(crate) fn is_submitted(&self) -> bool {
        self.submitted
    }

    /// Whether `request` is this form's own submission: its name, given by
    /// `request.form(name)`, came back in the hidden `FORM_NAME_KEY` field.
    pub(crate) fn sent_by(&self, request: &Request) -> bool {
        self.name.is_some_and(|name| {
            request.prisme.data.get(FORM_NAME_KEY).map(String::as_str) == Some(name)
        })
    }

    /// Only the form whose name came back (`sent`) is submitted, whatever
    /// marked it so (`add_value` does). A GET search sent empty stays unsent.
    pub(crate) fn keep_submitted_if(&mut self, sent: bool) {
        self.submitted &= sent;
    }
}

#[cfg(test)]
mod save_comportement_tests {
    use super::{Forms, SaveMode};

    #[test]
    fn a_form_starts_open() {
        assert!(matches!(Forms::new("csrf").save_mode, SaveMode::Open));
    }

    // `(force_invalid, validated, has_errors)` -> allowed: only a validated form,
    // not force-invalidated and without an error, may be saved.
    #[test]
    fn a_form_may_be_saved_only_validated_unforced_and_without_error() {
        let cases = [
            (false, true, false, true),
            (true, true, false, false),
            (false, false, false, false),
            (false, true, true, false),
            (true, false, false, false),
            (true, true, true, false),
            (false, false, true, false),
            (true, false, true, false),
        ];
        for (force_invalid, validated, errors, allowed) in cases {
            let mut form = Forms::new("csrf");
            form.force_invalid = force_invalid;
            form.validated = validated;
            if errors {
                form.errors.push("refused".to_string());
            }
            assert_eq!(
                form.is_save_allowed(),
                allowed,
                "force_invalid={force_invalid} validated={validated} errors={errors}"
            );
        }
    }

    #[test]
    fn a_field_error_alone_forbids_the_save() {
        use crate::forms::fields::TextField;

        let mut form = Forms::new("csrf");
        form.field(&TextField::text("name"));
        form.validated = true;
        assert!(form.is_save_allowed());
        form.fields
            .get_mut("name")
            .unwrap()
            .set_error("bad".to_string());
        assert!(!form.is_save_allowed());
    }

    #[test]
    fn a_form_starts_without_a_name_and_set_name_keeps_it() {
        let mut form = Forms::new("csrf");
        assert_eq!(form.name, None);
        form.set_name("article");
        assert_eq!(form.name, Some("article"));
    }
}

#[cfg(test)]
mod fields_access_tests {
    use std::sync::Arc;

    use super::Forms;
    use crate::{
        forms::{
            constants::FORM_NAME_KEY,
            fields::{BinaryField, FileField, FileSize, TextField},
        },
        security::constants::CSRF_TOKEN_KEY,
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
}

#[cfg(test)]
mod fill_from_model_tests {
    use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
    use sea_orm::sea_query::ColumnType;
    use serde::Serialize;
    use serde_json::json;

    use super::Forms;
    use crate::{
        forms::{
            constants::FORM_NAME_KEY,
            fields::{
                BooleanField, DateField, DateTimeField, JSONField, NumericField, TextField,
                TimeField,
            },
        },
        security::constants::CSRF_TOKEN_KEY,
    };

    fn article() -> Forms {
        let mut form = Forms::new("csrf");
        form.set_name("article");
        form.field(&TextField::text("title"));
        form.field(&TextField::text("summary"));
        form.field(&NumericField::integer("views"));
        form.field(&BooleanField::new("published"));
        form
    }

    fn value<'a>(form: &'a Forms, name: &str) -> &'a str {
        form.fields()[name].value()
    }

    #[test]
    fn json_fills_the_fields_of_the_same_name() {
        let mut form = article();
        form.fill_from_model(&json!({
            "title": "Hello", "views": 3, "published": true, "author_id": 7
        }));
        assert_eq!(value(&form, "title"), "Hello", "no quotes around a text");
        assert_eq!(value(&form, "views"), "3");
        assert_eq!(value(&form, "published"), "true");
        assert!(!form.fields().contains_key("author_id"));
        assert!(form.code_values.is_empty(), "`save` writes no other column");
    }

    /// Each field reads back the value the row held.
    #[test]
    fn a_struct_fills_the_fields_with_values_they_read_back() {
        #[derive(Serialize)]
        struct Row {
            views: i32,
            published: bool,
            born: NaiveDate,
            seen: NaiveDateTime,
            sent: DateTime<Utc>,
            opens: NaiveTime,
            options: serde_json::Value,
        }
        let born = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let seen = born.and_hms_opt(3, 4, 5).unwrap();
        let row = Row {
            views: 3,
            published: false,
            born,
            seen,
            sent: seen.and_utc(),
            opens: NaiveTime::from_hms_micro_opt(3, 4, 5, 123_456).unwrap(),
            options: json!({ "a": [1] }),
        };

        let mut form = article();
        form.field(&DateField::new("born"));
        form.field(&DateTimeField::new("seen"));
        form.field(&DateTimeField::new("sent"));
        form.field(&TimeField::new("opens"));
        form.field(&JSONField::new("options"));
        form.field_mut("views")
            .unwrap()
            .apply_column_type(&ColumnType::Integer);
        form.field_mut("sent")
            .unwrap()
            .apply_column_type(&ColumnType::TimestampWithTimeZone);
        form.fill_from_model(&row);

        let read = |name: &str| form.fields()[name].to_value().unwrap().unwrap();
        assert_eq!(read("views"), sea_orm::Value::from(row.views));
        assert_eq!(read("published"), sea_orm::Value::from(row.published));
        assert_eq!(read("born"), sea_orm::Value::from(row.born));
        assert_eq!(read("seen"), sea_orm::Value::from(row.seen));
        assert_eq!(read("sent"), sea_orm::Value::from(row.sent));
        assert_eq!(read("opens"), sea_orm::Value::from(row.opens));
        assert_eq!(read("options"), sea_orm::Value::from(row.options.clone()));
    }

    #[test]
    fn a_json_column_holding_a_text_alone_reads_back_as_that_text() {
        for text in ["abc", "12", "true", "null", ""] {
            let mut form = Forms::new("csrf");
            form.field(&JSONField::new("options"));
            form.fill_from_model(&json!({ "options": text }));
            assert_eq!(
                form.fields()["options"].to_value(),
                Ok(Some(sea_orm::Value::from(json!(text)))),
                "{text:?}"
            );
        }
    }

    /// Only a time the request sent counts: one the code set is written as is.
    #[test]
    fn only_a_time_the_request_sent_is_sent_to_the_second() {
        let mut form = Forms::new("csrf");
        for name in ["sent", "empty", "code"] {
            form.field(&TimeField::new(name));
        }
        form.field(&DateTimeField::new("seen"));
        form.field(&TextField::text("title"));
        let body = [
            ("sent", "03:04:05"),
            ("empty", ""),
            ("code", "03:04:05"),
            ("seen", "2026-01-02T03:04:05"),
            ("title", "03:04:05"),
        ]
        .map(|(name, value)| (name.to_string(), value.to_string()));
        form.fill(&body.into_iter().collect(), axum::http::Method::POST);
        form.add_value("code", "03:04:05");

        let mut names = form.sent_to_the_second();
        names.sort_unstable();
        assert_eq!(names, ["seen", "sent"]);
    }

    #[test]
    fn a_null_or_missing_column_leaves_its_field_empty() {
        let mut form = article();
        form.fill_from_model(&json!({ "title": "Hello", "summary": null }));
        assert_eq!(value(&form, "summary"), "");
        assert_eq!(value(&form, "views"), "");
    }

    #[test]
    fn passwords_the_token_and_the_form_name_are_never_filled() {
        let mut form = article();
        form.field(&TextField::password("password"));
        form.field(&TextField::text("api_key"));
        form.field_mut("api_key")
            .unwrap()
            .get_field_config_mut()
            .mark_password();

        form.fill_from_model(&json!({
            "title": "Hello",
            "password": "$argon2id$hash",
            "api_key": "secret",
            CSRF_TOKEN_KEY: "other",
            FORM_NAME_KEY: "other",
        }));

        assert_eq!(value(&form, "title"), "Hello");
        assert_eq!(value(&form, "password"), "");
        assert_eq!(value(&form, "api_key"), "");
        assert_eq!(value(&form, CSRF_TOKEN_KEY), "csrf");
        assert_eq!(value(&form, FORM_NAME_KEY), "article");
    }

    #[test]
    fn a_filled_form_is_not_submitted() {
        let mut form = article();
        form.fill_from_model(&json!({ "title": "Hello" }));
        assert!(!form.is_submitted());
    }

    #[test]
    fn a_row_that_is_no_object_changes_nothing() {
        let mut form = article();
        form.fill_from_model(&json!(["Hello"]));
        assert_eq!(value(&form, "title"), "");
    }
}
