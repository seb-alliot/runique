//! `Forms` as the templates read it.
use std::{borrow::Cow, collections::HashMap};

use serde::{
    Serialize,
    ser::{SerializeStruct, Serializer},
};
use serde_json::Value;

use super::Forms;
use crate::{
    forms::{fields::HoneypotField, traits::form_field::FormField},
    log::TraceResult,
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
        let rendered_fields: HashMap<&str, String> = self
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
                    (name.as_str(), html)
                })
                .collect();
        state.serialize_field("rendered_fields", &rendered_fields)?;

        let fields_data: HashMap<&str, JsonFieldData<'_>> = self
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
