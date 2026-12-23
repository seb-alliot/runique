use std::sync::OnceLock;

use tera::Tera;

use crate::{
    component,
    templates::constants::{ADMIN_TEMPLATES, ERROR_CORPS, SIMPLE_TEMPLATES},
};

static INTERNAL_TEMPLATES: OnceLock<Vec<&'static str>> = OnceLock::new();

fn internal_templates() -> &'static [&'static str] {
    INTERNAL_TEMPLATES
        .get_or_init(|| {
            SIMPLE_TEMPLATES
                .iter()
                .chain(ERROR_CORPS.iter())
                .chain(ADMIN_TEMPLATES.iter())
                .map(|(name, _)| *name)
                .chain(component::all().map(|component| component.name))
                .collect()
        })
        .as_slice()
}

/// The templates of `tera` the developer wrote, Runique's own left out: the
/// list the debug page offers when a template fails.
#[must_use]
pub(crate) fn dev_templates(tera: &Tera) -> Vec<String> {
    tera.get_template_names()
        .filter(|name| !internal_templates().contains(name))
        .map(str::to_string)
        .collect()
}
