//! Every component and block Runique has, and the file names it refuses.
use std::path::Path;

use runique_i18n::keys::framework::build::error;
use tera::ComponentArgType;

#[cfg(not(feature = "admin"))]
use super::BlockEntry;
#[cfg(feature = "admin")]
use super::keys::admin::{blocks, components as admin_components};
use super::{keys::form, parse::source};
use crate::translation::tf;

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
    /// `None` when it changes, or may be `none`: a typed parameter refuses it.
    pub(crate) arg_type: Option<ComponentArgType>,
}

/// Without the admin: no block, and only the components of the forms.
#[cfg(not(feature = "admin"))]
pub(super) fn blocks() -> Vec<BlockEntry> {
    Vec::new()
}

#[cfg(not(feature = "admin"))]
fn admin_components() -> impl Iterator<Item = Component> {
    std::iter::empty()
}

/// The components of every theme, the closed ones included.
pub(super) fn components() -> impl Iterator<Item = Component> {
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

/// Refuses the project's file `path` when it holds a `{% dev_block %}`: the tag
/// is gone, and Tera would only say it doesn't know it.
pub(crate) fn refuse_dev_block(content: &str, path: &Path) -> Result<(), String> {
    if source::tags(content).any(|tag| tag.word == "dev_block") {
        return Err(tf(error::DEV_BLOCK_REMOVED, &[path.display().to_string()]));
    }
    Ok(())
}

pub(crate) fn key_of(component: &Component) -> &'static str {
    component.key.unwrap_or(component.name)
}
