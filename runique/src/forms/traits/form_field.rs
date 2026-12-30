//! `FormField`: what every form field implements (validation, rendering, the
//! value its column stores), on top of its `FieldConfig`.
use async_trait::async_trait;
use dyn_clone::DynClone;
use sea_orm::sea_query::ColumnType;
use serde::Serialize;
use serde_json::{Map, Value, json};
use tera::{Context, TeraResult};

use crate::{
    aliases::ATera,
    forms::{
        config::{BoolChoice, FieldBounds, FieldConfig},
        fields::{FileSize, upload::is_staged_upload},
    },
    translation::tf,
};

/// Common trait to access a field's configuration
pub trait FieldAccess {
    fn get_field_config(&self) -> &FieldConfig;
    fn get_field_config_mut(&mut self) -> &mut FieldConfig;

    /// `true` if the field's value must never be exposed.
    ///
    /// The framework's single point of truth on this: rendering, filling,
    /// logging and auditing all go through here instead of each comparing
    /// `field_type()` to the string `"password"` on their own.
    fn is_password(&self) -> bool {
        self.get_field_config().is_password()
    }
}

impl FieldAccess for FieldConfig {
    fn get_field_config(&self) -> &FieldConfig {
        self
    }

    fn get_field_config_mut(&mut self) -> &mut FieldConfig {
        self
    }
}

/// A file part sent under a text field's name: its value is the path the upload
/// was staged at, which a re-rendered form would show back.
pub(crate) fn is_staged_path(value: &str) -> bool {
    value.contains(".staging-") && value.split(',').any(|part| is_staged_upload(part.trim()))
}

/// `true`, with a warning, when the request sends `value` as a staged file's
/// path to a field that takes no file.
pub(crate) fn refuses_staged_path(config: &FieldConfig, value: &str) -> bool {
    let staged = is_staged_path(value);
    if staged {
        crate::log::forms::unexpected_file(&config.name);
    }
    staged
}

/// What every component of a field reads.
#[derive(Serialize)]
struct BaseContext<'a> {
    field: &'a FieldConfig,
    /// Left out when unnamed: templates read `form.name` unconditionally, so
    /// Tera fails the render of a form `try_form` never named.
    #[serde(skip_serializing_if = "Option::is_none")]
    form: Option<FormRef>,
    readonly: Value,
    disabled: Value,
}

#[derive(Serialize)]
struct FormRef {
    name: &'static str,
}

/// The message of a field whose component didn't render.
fn not_rendered(field: &FieldConfig, error: &tera::Error) -> String {
    tf(
        runique_i18n::keys::framework::forms::error::FINALIZE,
        &[field.component.name(), &error.to_string()],
    )
}

/// Behavior every form field widget implements: validation, HTML rendering,
/// and JSON serialization for client-side use. Most getters/setters have
/// default implementations built on [`FieldAccess`]. Only
/// [`FormField::accepts_column`], [`FormField::to_value`] and
/// [`FormField::check`] have none: each field type writes them.
#[async_trait]
pub trait FormField: FieldAccess + DynClone + std::fmt::Debug + Send + Sync {
    // ========================================================================
    // GETTERS - Default implementation via FieldAccess
    // ========================================================================

    fn name(&self) -> &str {
        &self.get_field_config().name
    }

    fn label(&self) -> &str {
        &self.get_field_config().label
    }

    fn value(&self) -> &str {
        &self.get_field_config().value
    }

    fn placeholder(&self) -> &str {
        &self.get_field_config().placeholder
    }

    fn field_type(&self) -> &str {
        &self.get_field_config().type_field
    }

    /// The name of the component that renders the field (`form.component.text`).
    fn component_name(&self) -> &'static str {
        self.get_field_config().component.name()
    }

    fn error(&self) -> Option<&String> {
        self.get_field_config().error.as_ref()
    }

    fn required(&self) -> bool {
        self.get_field_config().is_required.choice
    }

    // ========================================================================
    // SETTERS - Default implementation via FieldAccess
    // ========================================================================

    fn set_name(&mut self, name: &str) {
        self.get_field_config_mut().name = name.to_string();
    }

    fn set_label(&mut self, label: &str) {
        self.get_field_config_mut().label = label.to_string();
    }

    fn set_value(&mut self, value: &str) {
        self.get_field_config_mut().value = value.to_string();
    }

    fn set_placeholder(&mut self, placeholder: &str) {
        self.get_field_config_mut().placeholder = placeholder.to_string();
    }

    fn set_error(&mut self, message: String) {
        let config = self.get_field_config_mut();
        config.error = if message.is_empty() {
            None
        } else {
            Some(message)
        };
    }

    /// Resets the field error (explicit equivalent of `set_error("")`)
    fn clear_error(&mut self) {
        self.get_field_config_mut().error = None;
    }

    fn set_required(&mut self, required: bool, msg: Option<&str>) {
        self.get_field_config_mut().is_required =
            BoolChoice::new(required, msg.map(str::to_string));
    }

    fn set_html_attribute(&mut self, key: &str, value: &str) {
        self.get_field_config_mut()
            .html_attributes
            .insert(key.to_string(), value.to_string());
    }

    fn set_readonly(&mut self, readonly: bool, msg: Option<&str>) {
        self.get_field_config_mut().readonly = BoolChoice::new(readonly, msg.map(str::to_string));
    }

    fn set_disabled(&mut self, disabled: bool, msg: Option<&str>) {
        self.get_field_config_mut().disabled = BoolChoice::new(disabled, msg.map(str::to_string));
    }

    /// Sets a value that came from the request (`Forms::fill`), as opposed to
    /// one set by code. Same as `set_value` unless the field has to check where
    /// the value comes from: a file field only takes a path to a file this
    /// request uploaded.
    fn set_submitted_value(&mut self, value: &str) {
        if !refuses_staged_path(self.get_field_config(), value) {
            self.set_value(value);
        }
    }

    /// Sets the value a saved row holds in the field's column, given as JSON,
    /// written the way the field reads it back. A NULL leaves the field as it is.
    fn set_stored_value(&mut self, stored: &Value) {
        match stored {
            Value::Null => {}
            Value::String(text) => self.set_value(text),
            other => self.set_value(&other.to_string()),
        }
    }

    /// Holds an integer field to what its Rust column type can store. `false`
    /// if this isn't an integer field.
    fn set_type_bounds(&mut self, _min: i128, _max: i128) -> bool {
        false
    }

    /// The lengths or values this field accepts; none by default.
    fn bounds(&self) -> FieldBounds {
        FieldBounds::default()
    }

    /// Lowers the accepted upload size to the column's, if the field allows more.
    fn cap_max_size(&mut self, _bytes: u64) {}

    /// Model-defined ceiling for max_size (file fields only). None for other field types.
    fn model_max_size(&self) -> Option<u64> {
        None
    }

    /// Overrides the effective max_size. Returns Err if it exceeds the model ceiling.
    fn set_max_size_bounded(&mut self, _size: FileSize) -> Result<(), String> {
        Err(crate::translation::t(
            runique_i18n::keys::framework::forms::error::MAX_SIZE_UNSUPPORTED,
        )
        .into_owned())
    }

    /// The column this field is stored in, once given one.
    fn column_type(&self) -> Option<&ColumnType> {
        self.get_field_config().column_type.as_ref()
    }

    /// Whether this field can store `column` at all, checked before
    /// [`apply_column_type`](Self::apply_column_type). No default: a field
    /// type says which columns it takes, or it doesn't compile.
    fn accepts_column(&self, column: &ColumnType) -> bool;

    /// Gives the field its column: what it stores, and what it then holds the
    /// input to. Never loosens a bound already set. The caller has checked the
    /// field can store that column at all (`accepts_column`).
    fn apply_column_type(&mut self, column: &ColumnType) {
        self.get_field_config_mut().column_type = Some(column.clone());
    }

    /// The cleaned value, as the field's column stores it: `Ok(None)` when
    /// empty, or for a field that fills no column. No default: a field type
    /// says how it converts, or it doesn't compile.
    fn to_value(&self) -> Result<Option<sea_orm::Value>, String>;

    /// An empty valude leaves the column as it is instead of clearing it: a
    /// password not retyped, a file not re-uploaded.
    fn keeps_when_empty(&self) -> bool {
        self.is_password()
    }

    /// Whether the request sent this field a time, which its input shows to
    /// the second at most: an update then leaves the column as it is when only
    /// the fraction of a second differs.
    fn sent_to_the_second(&self) -> bool {
        false
    }

    /// Readonly or disabled: shown, never written. A disabled field isn't
    /// sent, so it would arrive empty; a readonly one is sent, so it can be
    /// forged.
    fn is_locked(&self) -> bool {
        let config = self.get_field_config();
        config.readonly.choice || config.disabled.choice
    }

    /// Checks the value, and replaces it by its cleaned form; `Err` carries the
    /// message to show. The error itself is set by [`validate`](Self::validate).
    async fn check(&mut self) -> Result<(), String>;

    /// Whether the value is valid: the field then has no error left, whoever
    /// set it, else the message of its refusal. The one place that does both:
    /// a field type writes [`check`](Self::check), not this.
    async fn validate(&mut self) -> bool {
        match self.check().await {
            Ok(()) => {
                self.clear_error();
                true
            }
            Err(message) => {
                self.set_error(message);
                false
            }
        }
    }

    /// Rendering context shared by **every** field: what [`render`](Self::render)
    /// starts from. The `form.component.*` components take `field`,
    /// `readonly.choice` and `disabled.choice`; without them, Tera 1 emitted no
    /// attribute and reported no error.
    fn base_context(&self) -> TeraResult<Context> {
        let field = self.get_field_config();
        Context::from_serialize(&BaseContext {
            field,
            form: field.form_name.map(|name| FormRef { name }),
            readonly: self.to_json_readonly(),
            disabled: self.to_json_disabled(),
        })
    }

    /// What the component of this field type reads besides
    /// [`base_context`](Self::base_context); a name found in both takes the
    /// value given here.
    fn own_context(&self) -> TeraResult<Context> {
        Ok(Context::new())
    }

    /// HTML rendering of the field: its component, given both contexts. A field
    /// type writes [`own_context`](Self::own_context), not this.
    fn render(&self, tera: &ATera) -> Result<String, String> {
        let context = self
            .base_context()
            .and_then(|mut context| {
                context.extend(self.own_context()?);
                Ok(context)
            })
            .map_err(|e| not_rendered(self.get_field_config(), &e))?;
        self.render_template(tera, &context)
    }

    /// Renders the field's component with `context`; a failure names the
    /// component and carries Tera's message.
    #[doc(hidden)]
    fn render_template(&self, tera: &ATera, context: &Context) -> Result<String, String> {
        let field = self.get_field_config();
        field
            .component
            .render(tera, context)
            .map_err(|e| not_rendered(field, &e))
    }

    /// Finalization (e.g., password hashing)
    async fn finalize(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// Whether the field is saving an upload and removes the stored file it
    /// takes the place of (a file field declared with `.replace()`): the
    /// update then has to tell it which file that is (`replaced_file`).
    fn awaits_replaced_file(&self) -> bool {
        false
    }

    /// The value the field's column held before the update that is writing a
    /// new one. A field that replaces removes that file once the write is
    /// committed; any other ignores it.
    fn replaced_file(&mut self, _stored: &str) {}

    /// Publishes external resources prepared by `finalize`, between the form's
    /// database write and its commit.
    async fn publish_uploads(&mut self) -> Result<(), String> {
        Ok(())
    }

    /// Removes any resources published by `publish_uploads` when the write
    /// doesn't commit.
    async fn rollback_uploads(&mut self) {}

    /// Performs post-write cleanup after the database write succeeds.
    async fn complete_uploads(&mut self) {}

    fn to_json_value(&self) -> Value {
        json!(self.get_field_config().value)
    }

    fn to_json_required(&self) -> Value {
        json!(self.get_field_config().is_required)
    }

    fn to_json_readonly(&self) -> Value {
        json!(self.get_field_config().readonly)
    }

    fn to_json_disabled(&self) -> Value {
        json!(self.get_field_config().disabled)
    }

    fn to_json_attributes(&self) -> Value {
        let map: Map<String, Value> = self
            .get_field_config()
            .html_attributes
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect();
        Value::Object(map)
    }

    fn to_json_meta(&self) -> Value {
        json!({})
    }
}

#[cfg(test)]
#[path = "tests/form_field.rs"]
mod tests;
