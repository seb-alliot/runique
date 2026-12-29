//! What a model of the admin changes on its own pages. Tera refuses two
//! components of the same name: each version is loaded under a name of its own,
//! and the one the pages call chooses between them by `current_resource`, the
//! model a page is about.
use std::collections::HashSet;

use super::source::{self, tags};
use crate::admin::template::literal;
use crate::component::{BlockEntry, Component, Replacements, Version, Written, block::signature};

/// What a page calls the model it is about.
const CURRENT_RESOURCE: &str = "current_resource";

/// The names of the versions start so.
const VERSIONS: [&str; 2] = ["admin.base.", "admin.model."];

/// Whether `template` is one of the versions of a component of Runique.
pub(crate) fn is_a_version(template: &str) -> bool {
    VERSIONS.iter().any(|prefix| template.starts_with(prefix))
}

/// `admin.component.badge` for the models without their own.
fn common_name(component: &Component) -> String {
    format!("admin.base.{}", in_theme(component))
}

/// The same for the model `key`, the `index`-th: two keys may read the same
/// once written as a name.
fn model_name(component: &Component, index: usize, key: &str) -> String {
    let key: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("admin.model.m{index}_{key}.{}", in_theme(component))
}

fn in_theme(component: &Component) -> &'static str {
    component
        .name
        .strip_prefix("admin.")
        .unwrap_or(component.name)
}

impl Replacements {
    /// What the model `key` changes on its own pages.
    pub(crate) fn add_model(&mut self, key: &str, model: Replacements) {
        if !model.is_empty() {
            self.models.push((key.to_string(), model));
        }
    }

    /// What each model changes: its key and the components, blocks included.
    pub(crate) fn model_changes(&self) -> impl Iterator<Item = (&str, Vec<Component>)> {
        self.models.iter().map(|(key, model)| {
            let blocks = model.composed.iter().map(|(block, _)| block.frame);
            let mut changed: Vec<Component> = model
                .replaced
                .iter()
                .map(|(component, _)| *component)
                .collect();
            for block in blocks {
                if !changed.iter().any(|component| component.name == block.name) {
                    changed.push(block);
                }
            }
            (key.as_str(), changed)
        })
    }

    /// What the pages of `model` show: its own changes, over the common ones.
    fn over(model: &Replacements, common: &Replacements) -> Self {
        let mut all = model.clone();
        all.replaced.extend(common.replaced.iter().cloned());
        all.composed.extend(common.composed.iter().cloned());
        all
    }

    pub(in crate::component) fn check_models(&self, blocks: &[BlockEntry]) -> Result<(), String> {
        let own: HashSet<&str> = self.own_components().map(|(name, _)| name).collect();
        for (key, model) in &self.models {
            literal(key)?;
            model.check_replaced()?;
            model.check_composed(blocks, &Self::over(model, self), &own)?;
        }
        Ok(())
    }

    /// `common`, each component a model changed given one version per model
    /// that did, and the choice between them.
    pub(in crate::component) fn with_models(
        &self,
        common: Vec<Written>,
        components: &[Component],
        blocks: &[BlockEntry],
    ) -> Result<Vec<Written>, String> {
        if self.models.is_empty() {
            return Ok(common);
        }
        let mut models = Vec::new();
        for (index, (key, model)) in self.models.iter().enumerate() {
            let pages = Self::over(model, self);
            let blocks = pages.write_blocks_of(self, components, blocks)?;
            models.push((index, key.as_str(), model, blocks));
        }

        let mut written = Vec::with_capacity(common.len());
        for base in common {
            let component = base.component;
            let mut versions = Vec::new();
            for (index, key, model, blocks) in &models {
                if !model.changes(&component) {
                    continue;
                }
                // A block it only composed takes the common frame, already in
                // another template with whatever is beside it.
                let content = match blocks
                    .iter()
                    .find(|(block, _)| block.name == component.name)
                {
                    Some((_, content)) if model.replaces(&component) => content.clone(),
                    Some((_, content)) => alone(content, component.name),
                    None => model.content_of(&component).to_string(),
                };
                let name = model_name(&component, *index, key);
                versions.push(Written {
                    component,
                    content: source::renamed(&content, component.name, &name),
                    name,
                    version: Version::Model(key.to_string()),
                    replaced: model.replaces(&component),
                    changed: true,
                });
            }
            if versions.is_empty() {
                written.push(base);
                continue;
            }
            let name = common_name(&component);
            written.push(Written {
                content: choice(&component, &name, &versions)?,
                name: component.name.to_string(),
                version: Version::Choice,
                replaced: false,
                changed: false,
                component,
            });
            written.push(Written {
                content: source::renamed(&base.content, component.name, &name),
                name,
                ..base
            });
            written.extend(versions);
        }
        Ok(written)
    }
}

/// The definition of `name` in `content`, without the others.
fn alone(content: &str, name: &str) -> String {
    source::definitions(content)
        .into_iter()
        .find(|definition| definition.name == name)
        .map(|found| format!("{}{}{{% endcomponent %}}", found.head, found.body))
        .unwrap_or_default()
}

/// The component the pages call: every parameter goes to the version of the
/// model the page is about, so each keeps its own default values.
fn choice(component: &Component, common: &str, versions: &[Written]) -> Result<String, String> {
    let info = signature(component.content, component.name)?;
    // Declared here, it is no longer among the `args`.
    let resource = info.is_some_and(|info| {
        info.args()
            .iter()
            .any(|arg| arg.name() == CURRENT_RESOURCE && !arg.is_implicit())
    });
    let resource = if resource {
        format!(" {CURRENT_RESOURCE}")
    } else {
        String::new()
    };
    let has_body = reads_its_body(component);
    let call = |name: &str| {
        let bare = format!("{{{{ <{name} {{...args}}{resource} /> }}}}");
        if !has_body {
            return bare;
        }
        format!(
            "{{% if body %}}{{% <{name} {{...args}}{resource}> %}}{{{{ body }}}}{{% </{name}> %}}{{% else %}}{bare}{{% endif %}}"
        )
    };

    let mut content = format!(
        r#"{{% component {}(@{CURRENT_RESOURCE}: string = "", ...args) %}}"#,
        component.name
    );
    for (index, version) in versions.iter().enumerate() {
        let Version::Model(key) = &version.version else {
            continue;
        };
        let tag = if index == 0 { "if" } else { "elif" };
        content.push_str(&format!(
            r#"{{% {tag} {CURRENT_RESOURCE} == "{}" %}}{}"#,
            literal(key)?,
            call(&version.name)
        ));
    }
    content.push_str(&format!(
        "{{% else %}}{}{{% endif %}}{{% endcomponent %}}",
        call(common)
    ));
    Ok(content)
}

/// Whether Runique gives `component` a body somewhere: its own then reads it.
fn reads_its_body(component: &Component) -> bool {
    tags(component.content).any(|tag| tag.word == "if" && tag.text.contains(" body "))
}
