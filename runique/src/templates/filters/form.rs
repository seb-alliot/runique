//! Tera `form` filter: HTML rendering of a form field by name from context.
use tera::{Error, Filter, Kwargs, State, TeraResult, Value};

use crate::forms::constants::FORM_NAME_KEY;

/// Renders a form, or a single field of it, from the serialized form in context.
///
/// Declares `is_safe()`: every string it returns is HTML produced by Runique's own
/// field renderer, never raw user input. This replaces the `| safe` the template
/// preprocessor used to append to `{% form.x %}`.
pub struct FormFilter;

impl Filter<&Value, TeraResult<Value>> for FormFilter {
    fn is_safe(&self) -> bool {
        true
    }

    fn call(&self, value: &Value, kwargs: Kwargs, _: &State) -> TeraResult<Value> {
        let Some(field_name) = kwargs.get::<&str>("field")? else {
            // Render full form
            return render_form_html(value);
        };

        // Reserved accessor `{% form.x.js %}` — the form's auto-collected <script>
        // block (real CSP nonce + resolved static URLs), pre-rendered once by
        // `renderer::render_js` and read as is: a `{% csp %}` tag written here would
        // reach the browser, the preprocessor only sees the template files. Django `form.media` style: in field-by-field
        // rendering the dev places it explicitly. Full-form rendering already
        // embeds it, so stateless filters never have to guess a last-field anchor.
        if field_name == "js" {
            return Ok(Value::safe_string(
                text(value, "rendered_js").unwrap_or_default(),
            ));
        }

        let Some(field) = rendered_field(value, field_name) else {
            return Err(Error::message(crate::translation::tf(
                runique_i18n::keys::framework::forms::error::FIELD_NOT_IN_FORM,
                &[field_name],
            )));
        };

        // The form's name, then the CSRF token, before the first field; the
        // honeypot after the last: the order of the full form.
        let place = Place::of(value, field_name);
        let mut parts = Vec::with_capacity(4);
        if place.first {
            parts.extend(rendered_field(value, FORM_NAME_KEY));
            parts.extend(rendered_field(value, "csrf_token"));
        }
        parts.push(field);
        if place.last {
            parts.extend(text(value, "honeypot_html"));
        }
        let output = parts.join("\n");

        Ok(Value::safe_string(&output))
    }
}

/// Single lookup path for the whole filter: the value it receives is either the
/// serialized form itself, or a struct wrapping it in a `form` field, so every key
/// is tried at both levels. Collapsed into one helper so the two shapes can never
/// drift apart across call sites.
///
/// `get_from_path` splits on `.`, so `key` must be a single, dot-free segment.
/// All call sites pass either a literal or a field name, which the template
/// preprocessor constrains to `[a-zA-Z0-9_]+`.
fn lookup<'v>(value: &'v Value, key: &'v str) -> Option<&'v Value> {
    value.get_from_path(key).or_else(|| {
        value
            .get_from_path("form")
            .and_then(|f| f.get_from_path(key))
    })
}

/// Reads `index` on a serialized field.
fn field_index(field: &Value) -> Option<u64> {
    field.get_from_path("index").and_then(|idx| idx.as_u64())
}

/// Where a field is among those of its form.
#[derive(Default)]
struct Place {
    first: bool,
    last: bool,
}

impl Place {
    /// The hidden fields written before the first one don't count as first;
    /// the last is the last of them all.
    fn of(value: &Value, field_name: &str) -> Self {
        let fields = lookup(value, "fields");
        let Some(current) = fields
            .and_then(|fields| fields.get_from_path(field_name))
            .and_then(field_index)
        else {
            return Self::default();
        };
        let (mut lowest, mut highest) = (None, None);
        for field in fields
            .and_then(Value::as_map)
            .into_iter()
            .flat_map(|fields| fields.values())
        {
            let Some(index) = field_index(field) else {
                continue;
            };
            highest = highest.max(Some(index));
            let name = field.get_from_path("name").and_then(|name| name.as_str());
            if !matches!(name, Some("csrf_token" | FORM_NAME_KEY)) {
                lowest = Some(lowest.map_or(index, |lowest: u64| lowest.min(index)));
            }
        }
        Self {
            first: lowest == Some(current),
            last: highest == Some(current),
        }
    }
}

/// The text under `key`, when there is one.
fn text<'v>(value: &'v Value, key: &'v str) -> Option<&'v str> {
    lookup(value, key)
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
}

/// The HTML of the field `name`, as the form rendered it.
fn rendered_field<'v>(value: &'v Value, name: &'v str) -> Option<&'v str> {
    find_rendered_fields(value)?.get_from_path(name)?.as_str()
}

fn find_rendered_fields(value: &Value) -> Option<&Value> {
    lookup(value, "rendered_fields")
}

/// Renders the complete form HTML
fn render_form_html(value: &Value) -> TeraResult<Value> {
    let Some(html) = find_html(value) else {
        return Err(Error::message(crate::translation::t(
            runique_i18n::keys::framework::forms::error::FORM_WITHOUT_HTML,
        )));
    };

    match text(value, "honeypot_html") {
        Some(hp) => Ok(Value::safe_string(&format!("{}\n{}", html, hp))),
        None => Ok(Value::safe_string(&html)),
    }
}

/// Intelligently searches for the "html" field
fn find_html(value: &Value) -> Option<String> {
    // 1. `value.html`, or `value.form.html` when the filter is applied on a struct
    //    wrapping the form
    if let Some(html) = lookup(value, "html").and_then(|v| v.as_str()) {
        return Some(html.to_string());
    }

    // 2. Rebuild from rendered_fields if html is absent
    if let Some(fields) = find_rendered_fields(value)
        && let Some(obj) = fields.as_map()
    {
        let html: Vec<&str> = obj.values().filter_map(|v| v.as_str()).collect();
        if !html.is_empty() {
            return Some(html.join("\n"));
        }
    }

    None
}
