//! The components of a form: `form.component.*`, and `form.internal.*` for the
//! ones kept closed.
use serde::{Deserialize, Serialize};
use tera::{Context, Tera};

use crate::component::{Component, ComponentKey, Implicit, keys::component_key::sealed::Sealed};
use crate::translation::tf;

/// A form component a project may replace, one per template and not per kind of
/// field: `Text` also renders emails, passwords and textareas. The replacement
/// takes the parameters of Runique's, or absorbs the ones it doesn't read with
/// a last `...rest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    /// `form.component.text`: text, email, password, url, phone, textarea, rich text.
    Text,
    /// `form.component.number`: integer, float, decimal, percent, range.
    Number,
    /// `form.component.boolean`: a single checkbox.
    Boolean,
    /// `form.component.checkbox`: a group of checkboxes.
    Checkbox,
    /// `form.component.radio`: a group of radio buttons.
    Radio,
    /// `form.component.select`: a list, one or several choices.
    Select,
    /// `form.component.datetime`: date, time, date and time, duration.
    Datetime,
    /// `form.component.file`: file, media, binary.
    File,
    /// `form.component.color`.
    Color,
    /// `form.component.special`: slug, UUID, JSON, IP address.
    Special,
    /// `form.component.errors`: the errors of the form itself, above its fields.
    Errors,
}

/// The file `templates/form/<folder>/<name>.html`, whose path gives the name
/// `form.<folder>.<name>`; `$file` is the name it had before.
macro_rules! form_component {
    ($folder:literal, $name:literal, $key:expr, $file:literal) => {
        Component {
            name: concat!("form.", $folder, ".", $name),
            key: $key,
            file: Some($file),
            content: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/templates/form/",
                $folder,
                "/",
                $name,
                ".html"
            )),
            implicit,
        }
    };
}

/// None: a field is rendered from Rust, every value passed.
fn implicit(_: &str) -> Option<Implicit> {
    None
}

/// A component a project may replace, under `Field::$variant`.
macro_rules! open {
    ($name:literal, $variant:ident, $file:literal) => {
        form_component!(
            "component",
            $name,
            Some(concat!(
                "component::keys::form::Field::",
                stringify!($variant)
            )),
            $file
        )
    };
}

/// A component kept closed.
macro_rules! closed {
    ($name:literal, $file:literal) => {
        form_component!("internal", $name, None, $file)
    };
}

impl Sealed for Field {}

impl ComponentKey for Field {
    fn component(self) -> Component {
        match self {
            Field::Text => open!("text", Text, "base_string.html"),
            Field::Number => open!("number", Number, "base_number.html"),
            Field::Boolean => open!("boolean", Boolean, "base_boolean.html"),
            Field::Checkbox => open!("checkbox", Checkbox, "base_checkbox.html"),
            Field::Radio => open!("radio", Radio, "base_radio.html"),
            Field::Select => open!("select", Select, "base_select.html"),
            Field::Datetime => open!("datetime", Datetime, "base_datetime.html"),
            Field::File => open!("file", File, "base_file.html"),
            Field::Color => open!("color", Color, "base_color.html"),
            Field::Special => open!("special", Special, "base_special.html"),
            Field::Errors => open!("errors", Errors, "form_errors.html"),
        }
    }
}

/// What renders a field: a component a project may replace, one kept closed
/// (it carries the security of the form), or the `csrf.html` template, which
/// `{% csrf %}` includes too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub(crate) enum FieldKey {
    Open(Field),
    Hidden,
    Honeypot,
    FormName,
    Csrf,
}

pub(in crate::component) const CSRF_TEMPLATE: &str = "csrf.html";

impl FieldKey {
    pub(crate) const ALL: [FieldKey; 15] = [
        FieldKey::Open(Field::Text),
        FieldKey::Open(Field::Number),
        FieldKey::Open(Field::Boolean),
        FieldKey::Open(Field::Checkbox),
        FieldKey::Open(Field::Radio),
        FieldKey::Open(Field::Select),
        FieldKey::Open(Field::Datetime),
        FieldKey::Open(Field::File),
        FieldKey::Open(Field::Color),
        FieldKey::Open(Field::Special),
        FieldKey::Open(Field::Errors),
        FieldKey::Hidden,
        FieldKey::Honeypot,
        FieldKey::FormName,
        FieldKey::Csrf,
    ];

    fn component(self) -> Option<Component> {
        match self {
            FieldKey::Open(field) => Some(field.component()),
            FieldKey::Hidden => Some(closed!("hidden", "base_hidden.html")),
            FieldKey::Honeypot => Some(closed!("honeypot", "base_honeypot.html")),
            FieldKey::FormName => Some(closed!("form_name", "base_form_name.html")),
            FieldKey::Csrf => None,
        }
    }

    /// The component's name, or the template's for the CSRF field.
    pub(crate) fn name(self) -> &'static str {
        self.component().map_or(CSRF_TEMPLATE, |c| c.name)
    }

    /// The HTML, always escaped. An argument the component doesn't declare,
    /// or a missing one, is Tera's error.
    pub(crate) fn render(self, tera: &Tera, context: &Context) -> Result<String, tera::Error> {
        match self.component() {
            Some(component) => tera.render_component(component.name, context, None, true),
            None => tera.render(CSRF_TEMPLATE, context),
        }
    }
}

impl From<FieldKey> for String {
    fn from(key: FieldKey) -> Self {
        key.name().to_string()
    }
}

impl TryFrom<String> for FieldKey {
    type Error = String;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::ALL
            .into_iter()
            .find(|key| key.name() == name)
            .ok_or_else(|| {
                tf(
                    runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                    &[&name],
                )
            })
    }
}

/// Every component of the theme.
pub(in crate::component) fn components() -> impl Iterator<Item = Component> {
    FieldKey::ALL.into_iter().filter_map(FieldKey::component)
}
