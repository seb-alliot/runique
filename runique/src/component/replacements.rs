//! The components a project replaces, checked before they are loaded.
use runique_i18n::keys::framework::build::error;
use tera::Tera;

#[cfg(feature = "admin")]
use super::keys::admin::blocks;
#[cfg(not(feature = "admin"))]
use super::registry::blocks;
use super::{
    BlockEntry, Part,
    parse::body,
    registry::{Component, components, key_of},
    signature::{check_signature, defines, not_defined},
};
use crate::translation::tf;

/// What the project changed: the components it replaced, filled by
/// `.with_component(…)` alone, and the blocks it composed, by `.with_block(…)`;
/// then the same for the pages of one model, by its key.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct Replacements {
    pub(super) replaced: Vec<(Component, String)>,
    pub(super) composed: Vec<(BlockEntry, Vec<Part>)>,
    #[cfg(feature = "admin")]
    pub(super) models: Vec<(String, Replacements)>,
}

/// Which of the versions of a component a template holds.
#[cfg(feature = "admin")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Version {
    /// The only one, or the one of every model without its own.
    Common,
    /// The one of the pages of this model.
    Model(String),
    /// None: the choice between them, under the name the pages call.
    Choice,
}

/// The template of a component, as Tera loads it.
#[derive(Clone, Debug)]
pub(crate) struct Written {
    pub(crate) component: Component,
    /// The name it is loaded under and defines.
    pub(crate) name: String,
    pub(crate) content: String,
    #[cfg(feature = "admin")]
    pub(crate) version: Version,
    /// The project gave its content: a block it only composed keeps Runique's.
    pub(crate) replaced: bool,
    /// The project replaced or composed it.
    #[cfg(feature = "admin")]
    pub(crate) changed: bool,
}

impl Written {
    /// As a message names it: its key, and the model it is for.
    pub(crate) fn label(&self) -> String {
        #[cfg(feature = "admin")]
        if let Version::Model(model) = &self.version {
            return format!("{} ({model})", key_of(&self.component));
        }
        key_of(&self.component).to_string()
    }

    /// Whether it is a component, not the choice between its versions.
    #[cfg(feature = "admin")]
    pub(crate) fn is_a_version(&self) -> bool {
        self.version != Version::Choice
    }

    #[cfg(not(feature = "admin"))]
    pub(crate) fn is_a_version(&self) -> bool {
        true
    }
}

impl Replacements {
    pub(crate) fn add(&mut self, component: Component, content: &str) {
        self.replaced.push((component, content.to_string()));
    }

    /// Whether the project changed nothing.
    pub(crate) fn is_empty(&self) -> bool {
        #[cfg(feature = "admin")]
        if !self.models.is_empty() {
            return false;
        }
        self.replaced.is_empty() && self.composed.is_empty()
    }

    pub(super) fn replaces(&self, component: &Component) -> bool {
        self.replaced
            .iter()
            .any(|(replaced, _)| replaced.name == component.name)
    }

    /// Whether `component` is replaced, or composed when it is a block.
    #[cfg(feature = "admin")]
    pub(super) fn changes(&self, component: &Component) -> bool {
        self.replaces(component)
            || self
                .composed
                .iter()
                .any(|(block, _)| block.frame.name == component.name)
    }

    /// Whether a model has its own version of `component`: the pages
    /// then call a choice between them, never a version itself.
    #[cfg(feature = "admin")]
    pub(super) fn chosen_by_model(&self, component: &Component) -> bool {
        self.models
            .iter()
            .any(|(_, model)| model.changes(component))
    }

    #[cfg(not(feature = "admin"))]
    pub(super) fn chosen_by_model(&self, _: &Component) -> bool {
        false
    }

    /// The project's content for `component`, else Runique's.
    pub(crate) fn content_of(&self, component: &Component) -> &str {
        self.replaced
            .iter()
            .find(|(replaced, _)| replaced.name == component.name)
            .map_or(component.content, |(_, content)| content.as_str())
    }

    /// The template of each component of the registry, the project's content
    /// in place of Runique's, each block written with its components; one per
    /// version when a model has its own.
    pub(crate) fn written(&self) -> Result<Vec<Written>, String> {
        let components: Vec<Component> = components().collect();
        let blocks = blocks();
        let common: Vec<Written> = components
            .iter()
            .map(|component| (*component, self.content_of(component).to_string()))
            .chain(self.write_blocks(&components, &blocks)?)
            .map(|(component, content)| Written {
                name: component.name.to_string(),
                content,
                #[cfg(feature = "admin")]
                version: Version::Common,
                replaced: self.replaces(&component),
                #[cfg(feature = "admin")]
                changed: self.changes(&component),
                component,
            })
            .collect();
        #[cfg(feature = "admin")]
        let common = self.with_models(common, &components, &blocks)?;
        Ok(common)
    }

    /// Before Tera loads them: each component replaced once, by a content
    /// that defines it, and the compositions of the blocks.
    pub(crate) fn check_contents(&self) -> Result<(), String> {
        let blocks = blocks();
        self.check_replaced()?;
        self.check_compositions(&blocks)?;
        #[cfg(feature = "admin")]
        self.check_models(&blocks)?;
        Ok(())
    }

    pub(super) fn check_replaced(&self) -> Result<(), String> {
        for (index, (component, content)) in self.replaced.iter().enumerate() {
            if self.replaced[..index]
                .iter()
                .any(|(c, _)| c.name == component.name)
            {
                return Err(tf(error::COMPONENT_REPLACED_TWICE, &[key_of(component)]));
            }
            if !defines(content, component.name) {
                return Err(not_defined(component));
            }
        }
        Ok(())
    }

    /// Every component in `loaded`, Runique's and the project's, reads only
    /// what it declares, and declares the CSRF token when it writes it.
    pub(crate) fn check_bodies(&self, loaded: &Tera) -> Result<(), String> {
        let written: Vec<(String, String)> = self
            .written()?
            .into_iter()
            .filter(Written::is_a_version)
            .map(|written| (written.label(), written.content))
            .collect();
        body::check(
            loaded,
            written
                .iter()
                .map(|(label, content)| (label.as_str(), content.as_str()))
                .chain(self.own_components()),
        )
    }

    /// Each replacement in `loaded` takes what Runique passes to its own
    /// component, read from `runique`, where nothing is replaced.
    pub(crate) fn check_signatures(&self, runique: &Tera, loaded: &Tera) -> Result<(), String> {
        let written = self.written()?;
        for version in written.iter().filter(|written| written.replaced) {
            let component = &version.component;
            let (Some(expected), Some(given)) = (
                runique.get_component_definition(component.name),
                loaded.get_component_definition(&version.name),
            ) else {
                return Err(not_defined(component));
            };
            check_signature(component, &expected, &given)?;
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "admin"))]
#[path = "tests/admin_tests.rs"]
mod admin_tests;
#[cfg(test)]
#[path = "tests/block_tests.rs"]
mod block_tests;
#[cfg(test)]
#[path = "tests/body_tests.rs"]
mod body_tests;
#[cfg(all(test, feature = "admin"))]
#[path = "tests/model_tests.rs"]
mod model_tests;
#[cfg(test)]
#[path = "tests/component.rs"]
mod tests;
