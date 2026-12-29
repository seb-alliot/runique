//! What the body of a component reads, checked at startup: Tera only looks up
//! a variable when it renders, and an undeclared one is always missing there,
//! since a component sees nothing of the page but its parameters.
use std::{
    collections::{BTreeSet, HashSet},
    sync::LazyLock,
};

use regex::Regex;
use runique_i18n::keys::framework::build::error;
use tera::{ComponentInfo, Tera};

use super::source::{Definition, definitions, tags};
use crate::component::closest::closest;
use crate::component::keys::form::CSRF_TEMPLATE;
use crate::{templates::preprocess::preprocess, translation::tf};

const CSRF_TOKEN: &str = "csrf_token";

/// The names of the components a form renders start so.
const IN_A_FORM: &str = "form.";

/// The variables a `for` or a `set` creates.
static LOCAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\{%-?\s*(?:for\s+(\w+)(?:\s*,\s*(\w+))?\s+in\b|set(?:_global)?\s+(\w+))").unwrap()
});

static INCLUDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\{%-?\s*include\s+["'`]([^"'`]+)["'`]"#).unwrap());

/// A body as an ordinary template, which Tera can list the variables of.
struct Body {
    /// The component as a message names it.
    label: String,
    name: String,
    template: String,
    /// Read apart: what they include sees the locals of the body, which Tera
    /// would report as unknown.
    included: Vec<String>,
    locals: HashSet<String>,
}

impl Body {
    /// The body of `definition`, with the source of its template.
    fn of(label: &str, definition: &Definition<'_>) -> (Self, String) {
        let mut source = String::new();
        let mut written = 0;
        let mut included = Vec::new();
        let mut locals = HashSet::new();
        for tag in tags(definition.body) {
            if let Some(caps) = INCLUDE.captures(tag.text) {
                source.push_str(&definition.body[written..tag.at.start]);
                written = tag.at.end;
                included.push(caps[1].to_string());
            } else if let Some(caps) = LOCAL.captures(tag.text) {
                locals.extend(
                    caps.iter()
                        .skip(1)
                        .flatten()
                        .map(|m| m.as_str().to_string()),
                );
            }
        }
        source.push_str(&definition.body[written..]);
        let body = Self {
            label: label.to_string(),
            name: definition.name.clone(),
            template: format!("{}.body", definition.name),
            included,
            locals,
        };
        (body, source)
    }

    /// The variables the body reads from outside itself, sorted.
    fn reads(&self, analysed: &Tera) -> Result<BTreeSet<String>, String> {
        let variables = |template: &str| {
            analysed
                .get_template_variables(template)
                .map_err(|e| e.to_string())
        };
        let mut read: BTreeSet<String> = variables(&self.template)?
            .into_iter()
            .map(str::to_string)
            .collect();
        for template in &self.included {
            read.extend(
                variables(template)?
                    .into_iter()
                    .filter(|name| !self.locals.contains(*name))
                    .map(str::to_string),
            );
        }
        Ok(read)
    }
}

/// Every component the `contents` define, each given with the name a message
/// gives it, reads only what it declares. `loaded` holds them all.
pub(in crate::component) fn check<'a>(
    loaded: &Tera,
    contents: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<(), String> {
    // The tag's own template also reads the field of a form, when there is
    // one: here, it only stands for the token.
    let mut templates = vec![(CSRF_TEMPLATE.to_string(), format!("{{{{ {CSRF_TOKEN} }}}}"))];
    let mut bodies = Vec::new();
    for (label, content) in contents {
        for definition in definitions(&preprocess(content)) {
            let (body, source) = Body::of(label, &definition);
            templates.push((body.template.clone(), source));
            bodies.push(body);
        }
    }
    let mut analysed = loaded.clone();
    analysed
        .add_raw_templates(templates)
        .map_err(|e| e.to_string())?;

    for body in &bodies {
        if let Some(info) = loaded.get_component_definition(&body.name) {
            check_reads(body, &info, &body.reads(&analysed)?)?;
        }
    }
    Ok(())
}

fn check_reads(body: &Body, info: &ComponentInfo, read: &BTreeSet<String>) -> Result<(), String> {
    let label = body.label.as_str();
    // Undeclared, the token is written empty, without an error. A default
    // would do the same on a page that doesn't hold it.
    let token_declared = info
        .args()
        .iter()
        .any(|arg| arg.name() == CSRF_TOKEN && arg.is_implicit() && arg.default().is_none());
    if read.contains(CSRF_TOKEN) && !token_declared {
        // The form adds the token itself, and gives its fields no page to read.
        let message = if body.name.starts_with(IN_A_FORM) {
            error::COMPONENT_CSRF_IN_FORM
        } else {
            error::COMPONENT_CSRF_NOT_DECLARED
        };
        return Err(tf(message, &[label]));
    }

    let declared: HashSet<String> = info
        .args()
        .iter()
        .map(|arg| arg.name())
        .chain(info.rest_param())
        .chain(["body"])
        .map(str::to_string)
        .collect();
    let unknown: Vec<&String> = read
        .iter()
        .filter(|name| !declared.contains(*name))
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    if let Some((name, meant)) = unknown
        .iter()
        .find_map(|name| Some((name.as_str(), closest(name, &declared)?)))
    {
        return Err(tf(
            error::COMPONENT_VARIABLE_NOT_DECLARED_HINT,
            &[label, name, meant],
        ));
    }
    let unknown = unknown
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ");
    Err(tf(
        error::COMPONENT_VARIABLE_NOT_DECLARED,
        &[label, unknown.as_str()],
    ))
}
