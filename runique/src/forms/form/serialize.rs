//! `Forms` as the templates read it.
use std::{borrow::Cow, collections::HashMap};

use serde::{Serialize, Serializer};
use serde_json::Value;

use super::Forms;
use crate::{
    aliases::StrMap,
    forms::{fields::HoneypotField, traits::form_field::FormField},
    security::html::escape::html_escape,
};

/// A field as the templates read it in `form.fields`, borrowed from the form.
#[derive(Serialize)]
struct JsonFieldData<'a> {
    name: &'a str,
    label: &'a str,
    field_type: &'a str,
    component: &'static str,
    value: &'a str,
    is_password: bool,
    placeholder: &'a str,
    index: usize,
    is_required: Value,
    readonly: Value,
    disabled: Value,
    html_attributes: Value,
    meta: Value,
    /// Absent without an error, not null.
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a str>,
}

impl<'a> JsonFieldData<'a> {
    fn of(index: usize, name: &'a str, field: &'a dyn FormField) -> Self {
        // A sensitive field's value never leaves, not even in a template
        // context: `form_fields` is inserted as is in the create/edit pages,
        // and nothing guarantees a user template won't display it.
        let is_password = field.is_password();
        Self {
            name,
            label: field.label(),
            field_type: field.field_type(),
            component: field.component_name(),
            value: if is_password { "" } else { field.value() },
            is_password,
            placeholder: field.placeholder(),
            index,
            // Asked of the field: one written outside Runique may answer its own.
            is_required: field.to_json_required(),
            readonly: field.to_json_readonly(),
            disabled: field.to_json_disabled(),
            html_attributes: field.to_json_attributes(),
            meta: field.to_json_meta(),
            error: field.error().map(String::as_str),
        }
    }
}

/// What a template reads of a form.
#[derive(Serialize)]
struct FormContext<'a> {
    /// Every error, by field name, the form's own under `global`.
    errors: StrMap,
    form_errors: &'a [String],
    js_files: &'a [String],
    rendered_js: &'a str,
    html: String,
    rendered_fields: HashMap<&'a str, String>,
    fields: HashMap<&'a str, JsonFieldData<'a>>,
    honeypot_html: String,
}

impl Forms {
    /// The HTML of each field, in display order; nothing without a renderer.
    fn rendered_pieces(&self) -> Vec<Result<String, String>> {
        let Some(renderer) = &self.renderer else {
            return Vec::new();
        };
        self.fields
            .values()
            .map(|field| renderer.render_field(field.as_ref()))
            .collect()
    }

    /// The full form, made of the fields and the script already rendered.
    fn full_html(
        &self,
        pieces: &[Result<String, String>],
        js: Option<&Result<String, String>>,
    ) -> Result<String, String> {
        let (Some(renderer), Some(js)) = (&self.renderer, js) else {
            return self.render();
        };
        let rendered = pieces.iter().map(|piece| match piece {
            Ok(html) => Ok(Cow::Borrowed(html.as_str())),
            Err(e) => Err(Cow::Borrowed(e.as_str())),
        });
        renderer.assemble(&self.fields, &self.errors, rendered, || {
            js.as_deref().map(Cow::Borrowed).map_err(Clone::clone)
        })
    }
}

/// A failed render, shown where the HTML would have been.
fn shown_error(error: &str) -> String {
    format!(
        "<p style='color:red'>Render error: {}</p>",
        html_escape(error)
    )
}

impl Serialize for Forms {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let js_files = self
            .renderer
            .as_ref()
            .map(|r| r.js_files.as_slice())
            .unwrap_or_default();

        // Pre-rendered <script> block (real CSP nonce + resolved static URLs) from
        // the canonical `js.html` template. The per-field form filter reuses this
        // instead of re-emitting raw `{% csp %}` / `{% static %}` tags, which the
        // load-time preprocessor never sees and `| safe` would ship verbatim.
        let js = self.renderer.as_ref().map(|r| r.render_js());
        let rendered_js = match &js {
            Some(Ok(script)) => script.as_str(),
            _ => "",
        };

        // Each field is rendered once, for the full form and for its own tag.
        let pieces = self.rendered_pieces();
        let html = self.full_html(&pieces, js.as_ref()).unwrap_or_else(|e| {
            crate::log::forms::form_render_failed(&e);
            shown_error(&e)
        });

        // A failed field is shown in its place, like a failed full render:
        // dropped, it would vanish from the page (a missing form name
        // then fails every submission with no trace on screen).
        let rendered_fields: HashMap<&str, String> = self
            .fields
            .keys()
            .zip(pieces)
            .map(|(name, piece)| {
                let html = piece.unwrap_or_else(|e| {
                    crate::log::forms::field_render_failed(name, &e);
                    shown_error(&e)
                });
                (name.as_str(), html)
            })
            .collect();

        let fields = self
            .fields
            .iter()
            .enumerate()
            .map(|(index, (name, field))| {
                (
                    name.as_str(),
                    JsonFieldData::of(index, name, field.as_ref()),
                )
            })
            .collect();

        let honeypot_html = match (&self.honeypot_field_name, &self.renderer) {
            (Some(name), Some(renderer)) => {
                let hp = HoneypotField::new(name);
                renderer
                    .render_field(&hp)
                    .inspect_err(|error| crate::log::forms::honeypot_not_rendered(error))
                    .unwrap_or_default()
            }
            _ => String::new(),
        };

        FormContext {
            errors: self.errors(),
            form_errors: &self.errors,
            js_files,
            rendered_js,
            html,
            rendered_fields,
            fields,
            honeypot_html,
        }
        .serialize(serializer)
    }
}
