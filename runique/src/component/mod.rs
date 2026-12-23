//! The components Runique renders with, by theme (`form` for the fields of a
//! form, `admin` for its panel), and the only ways to change them: a key and
//! the new content, given to `.with_component(…)`; a block and the components
//! it is made of, given to `.with_block(…)`.
use std::path::Path;

use runique_i18n::keys::framework::build::error;
use tera::{ComponentArg, ComponentArgType, ComponentInfo, Tera};

use crate::translation::tf;

#[cfg(feature = "admin")]
pub mod admin;
mod block;
mod body;
pub mod form;
mod source;

#[cfg(feature = "admin")]
use admin::{blocks, components as admin_components};
pub use block::{BlockEntry, BlockKey, Part, named, own};

mod sealed {
    pub trait Sealed {}
}

/// A component of Runique a project may replace: what `.with_component(…)`
/// takes. Each theme declares its own keys ([`form::Field`]; the components and
/// the blocks of `admin`).
pub trait ComponentKey: sealed::Sealed + Copy {
    #[doc(hidden)]
    fn component(self) -> Component;

    /// The name the replacement must define: `form.component.text`.
    fn name(self) -> &'static str {
        self.component().name
    }
}

/// An entry of the registry.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct Component {
    /// Its name in Tera, for the component and for the template holding it.
    pub(crate) name: &'static str,
    /// Its key as the project writes it; `None` for a component kept closed.
    pub(crate) key: Option<&'static str>,
    /// The template name a file of the project used to replace it under,
    /// refused at startup.
    pub(crate) file: Option<&'static str>,
    /// Runique's own definition; the frame, for a block.
    pub(crate) content: &'static str,
    /// What the pages calling it may hold for an implicit parameter, by name.
    /// Always `None` for a theme rendered from Rust, every value passed.
    pub(crate) implicit: fn(&str) -> Option<Implicit>,
}

/// A variable a page holds for the implicit parameters (`@name`) of the
/// components it calls.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct Implicit {
    pub(crate) arg_type: ComponentArgType,
    /// Held by every page: no default value needed.
    pub(crate) every_page: bool,
}

/// Without the admin: no block, and only the components of the forms.
#[cfg(not(feature = "admin"))]
fn blocks() -> Vec<BlockEntry> {
    Vec::new()
}

#[cfg(not(feature = "admin"))]
fn admin_components() -> impl Iterator<Item = Component> {
    std::iter::empty()
}

/// The components of every theme, the closed ones included.
fn components() -> impl Iterator<Item = Component> {
    form::components().chain(admin_components())
}

/// The registry: every component, then the frame of every block.
pub(crate) fn all() -> impl Iterator<Item = Component> {
    components().chain(blocks().into_iter().map(|block| block.frame))
}

/// Refuses the project's file `path`, loaded as the template `name`, when it
/// has the name of a component: it no longer replaces it, and would be ignored
/// without a word.
pub(crate) fn refuse_file(name: &str, path: &Path) -> Result<(), String> {
    let Some(component) = all().find(|component| component.file == Some(name)) else {
        return Ok(());
    };
    let path = path.display().to_string();
    Err(match component.key {
        Some(key) => tf(
            error::COMPONENT_FILE_REPLACED,
            &[path.as_str(), component.name, key],
        ),
        None => tf(
            error::COMPONENT_FILE_CLOSED,
            &[path.as_str(), component.name],
        ),
    })
}

/// What the project changed: the components it replaced, filled by
/// `.with_component(…)` alone, and the blocks it composed, by `.with_block(…)`.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct Replacements {
    replaced: Vec<(Component, String)>,
    composed: Vec<(BlockEntry, Vec<Part>)>,
}

impl Replacements {
    pub(crate) fn add(&mut self, component: Component, content: &str) {
        self.replaced.push((component, content.to_string()));
    }

    /// Whether a component is replaced, the compositions left aside.
    pub(crate) fn replaces_a_component(&self) -> bool {
        !self.replaced.is_empty()
    }

    /// The project's content for `component`, else Runique's.
    pub(crate) fn content_of(&self, component: &Component) -> &str {
        self.replaced
            .iter()
            .find(|(replaced, _)| replaced.name == component.name)
            .map_or(component.content, |(_, content)| content.as_str())
    }

    /// The template of each component of the registry, the project's content
    /// in place of Runique's, each block written with its components.
    pub(crate) fn written(&self) -> Result<Vec<(Component, String)>, String> {
        let components: Vec<Component> = components().collect();
        let blocks = self.write_blocks(&components, &blocks())?;
        Ok(components
            .into_iter()
            .map(|component| (component, self.content_of(&component).to_string()))
            .chain(blocks)
            .collect())
    }

    /// Before Tera loads them: each component replaced once, by a content
    /// that defines it, and the compositions of the blocks.
    pub(crate) fn check_contents(&self) -> Result<(), String> {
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
        self.check_compositions(&blocks())
    }

    /// Every component in `loaded`, Runique's and the project's, reads only
    /// what it declares, and declares the CSRF token when it writes it.
    pub(crate) fn check_bodies(&self, loaded: &Tera) -> Result<(), String> {
        let written = self.written()?;
        body::check(
            loaded,
            written
                .iter()
                .map(|(component, content)| (key_of(component), content.as_str()))
                .chain(self.own_components()),
        )
    }

    /// Each replacement in `loaded` takes what Runique passes to its own
    /// component, read from `runique`, where nothing is replaced.
    pub(crate) fn check_signatures(&self, runique: &Tera, loaded: &Tera) -> Result<(), String> {
        for (component, _) in &self.replaced {
            let (Some(expected), Some(given)) = (
                runique.get_component_definition(component.name),
                loaded.get_component_definition(component.name),
            ) else {
                return Err(not_defined(component));
            };
            check_signature(component, &expected, &given)?;
        }
        Ok(())
    }
}

fn key_of(component: &Component) -> &'static str {
    component.key.unwrap_or(component.name)
}

fn not_defined(component: &Component) -> String {
    tf(
        error::COMPONENT_NOT_DEFINED,
        &[key_of(component), component.name],
    )
}

fn defines(content: &str, name: &str) -> bool {
    source::definitions(content)
        .iter()
        .any(|definition| definition.name == name)
}

/// Runique's signature is the contract: a parameter with no default is always
/// passed, one with a default only sometimes. An implicit one is not passed but
/// read from the page, when the theme has pages.
fn check_signature(
    component: &Component,
    expected: &ComponentInfo,
    given: &ComponentInfo,
) -> Result<(), String> {
    let key = key_of(component);
    let on_page = |param: &ComponentArg| {
        param
            .is_implicit()
            .then(|| (component.implicit)(param.name()))
            .flatten()
    };

    if given.rest_param().is_none() {
        let undeclared = names(
            expected
                .args()
                .iter()
                .filter(|p| arg(given, p).is_none() && on_page(p).is_none()),
        );
        if !undeclared.is_empty() {
            return Err(tf(error::COMPONENT_PARAM_NOT_DECLARED, &[key, &undeclared]));
        }
    }

    let not_passed = names(given.args().iter().filter(|p| {
        let passed = arg(expected, p).is_some_and(|passed| {
            passed.default().is_none() && (p.is_implicit() || !passed.is_implicit())
        });
        let found = on_page(p).is_some_and(|implicit| implicit.every_page);
        p.default().is_none() && !passed && !found
    }));
    if !not_passed.is_empty() {
        return Err(tf(error::COMPONENT_PARAM_NOT_PASSED, &[key, &not_passed]));
    }

    for param in given.args() {
        let passed = arg(expected, param)
            .map(ComponentArg::arg_type)
            .or_else(|| on_page(param).map(|implicit| Some(implicit.arg_type)));
        if let (Some(typ), Some(passed)) = (param.arg_type(), passed)
            && !takes(typ, passed)
        {
            let passed = passed.map_or("any", |typ| typ.as_str());
            return Err(tf(
                error::COMPONENT_PARAM_TYPE,
                &[key, param.name(), typ.as_str(), passed],
            ));
        }
    }
    Ok(())
}

/// The parameter of `info` that has the name of `param`.
fn arg<'a>(info: &'a ComponentInfo, param: &ComponentArg) -> Option<&'a ComponentArg> {
    info.args().iter().find(|a| a.name() == param.name())
}

fn names<'a>(args: impl Iterator<Item = &'a ComponentArg>) -> String {
    args.map(|a| format!("`{}`", a.name()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether a parameter of type `typ` takes every value of type `passed`.
fn takes(typ: ComponentArgType, passed: Option<ComponentArgType>) -> bool {
    match passed {
        Some(passed) if typ == ComponentArgType::Number => matches!(
            passed,
            ComponentArgType::Number | ComponentArgType::Integer | ComponentArgType::Float
        ),
        Some(passed) => typ == passed,
        None => false,
    }
}

#[cfg(all(test, feature = "admin"))]
mod admin_tests;
#[cfg(test)]
mod block_tests;
#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod tests;
