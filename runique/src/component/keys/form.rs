//! The components of a form: `form.component.*`, and `form.internal.*` for the
//! ones kept closed.
use serde::{Deserialize, Serialize};
use tera::{Context, Tera};

use crate::component::{
    Component, ComponentKey, Implicit,
    keys::component_key::{component_keys, entry},
};
use crate::translation::tf;

component_keys! {
    /// A form component a project may replace, one per template and not per kind of
    /// field: `Text` also renders emails, passwords and textareas. The replacement
    /// takes the parameters of Runique's, or absorbs the ones it doesn't read with
    /// a last `...rest`.
    Field in "form" / "component" {
        /// text, email, password, url, phone, textarea, rich text.
        Text => "text" was "base_string.html",
        /// integer, float, decimal, percent, range.
        Number => "number" was "base_number.html",
        /// a single checkbox.
        Boolean => "boolean" was "base_boolean.html",
        /// a group of checkboxes.
        Checkbox => "checkbox" was "base_checkbox.html",
        /// a group of radio buttons.
        Radio => "radio" was "base_radio.html",
        /// a list, one or several choices.
        Select => "select" was "base_select.html",
        /// date, time, date and time, duration.
        Datetime => "datetime" was "base_datetime.html",
        /// file, media, binary.
        File => "file" was "base_file.html",
        /// a color picker.
        Color => "color" was "base_color.html",
        /// slug, UUID, JSON, IP address.
        Special => "special" was "base_special.html",
        /// the puzzle of a captcha.
        Captcha => "captcha",
        /// the errors of the form itself, above its fields.
        Errors => "errors" was "form_errors.html",
    }
}

/// None: a field is rendered from Rust, every value passed.
fn implicit(_: &str) -> Option<Implicit> {
    None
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
    const NOT_REPLACEABLE: [FieldKey; 4] = [
        FieldKey::Hidden,
        FieldKey::Honeypot,
        FieldKey::FormName,
        FieldKey::Csrf,
    ];

    pub(crate) fn all() -> impl Iterator<Item = FieldKey> {
        Field::ALL
            .iter()
            .copied()
            .map(FieldKey::Open)
            .chain(Self::NOT_REPLACEABLE)
    }

    fn component(self) -> Option<Component> {
        match self {
            FieldKey::Open(field) => Some(field.component()),
            FieldKey::Hidden => Some(entry!(
                "form",
                "internal",
                "hidden",
                None,
                Some("base_hidden.html")
            )),
            FieldKey::Honeypot => Some(entry!(
                "form",
                "internal",
                "honeypot",
                None,
                Some("base_honeypot.html")
            )),
            FieldKey::FormName => Some(entry!(
                "form",
                "internal",
                "form_name",
                None,
                Some("base_form_name.html")
            )),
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
        Self::all().find(|key| key.name() == name).ok_or_else(|| {
            tf(
                runique_i18n::keys::framework::forms::error::TEMPLATE_MISSING,
                &[&name],
            )
        })
    }
}

/// Every component of the theme.
pub(in crate::component) fn components() -> impl Iterator<Item = Component> {
    FieldKey::all().filter_map(FieldKey::component)
}
