//! The blocks: a frame, itself a component, with a marker Runique replaces by
//! the calls of the components it is made of. Tera names a component where it
//! is called, never by a variable: the template of a block is written before
//! Tera loads it.
use std::collections::HashSet;

use runique_i18n::keys::framework::build::error;
use tera::{ComponentArg, ComponentArgType, ComponentInfo, Tera, Value};

use super::{
    Component, ComponentKey, Replacements, key_of,
    parse::source::{definitions, tags},
    signature::{defines, names, not_defined},
    takes,
};
use crate::translation::tf;

/// Where the frame of a block shows its components: written once, as is.
pub(super) const MARKER: &str = "{% components %}";

/// The names Runique keeps for its own components.
const RESERVED: [&str; 2] = ["admin.", "form."];

/// A block of Runique: `.with_block(…)` changes the components it is made of,
/// `.with_component(…)` its frame.
pub trait BlockKey: ComponentKey {
    /// The components Runique puts in it, in order.
    fn parts(self) -> Vec<Part>;

    /// Those it doesn't work without: a composition must keep them.
    fn required(self) -> Vec<Part> {
        Vec::new()
    }
}

/// A component in a block: one of Runique's from its key (`.into()`), or the
/// project's own ([`own`], [`named`]).
#[derive(Clone, Debug)]
pub struct Part(Kind);

#[derive(Clone, Debug)]
enum Kind {
    Runique(&'static str),
    Own { name: String, content: String },
    Named(String),
}

impl Part {
    fn name(&self) -> &str {
        match &self.0 {
            Kind::Runique(name) => name,
            Kind::Own { name, .. } | Kind::Named(name) => name,
        }
    }
}

impl<K: ComponentKey> From<K> for Part {
    fn from(key: K) -> Self {
        Self(Kind::Runique(key.name()))
    }
}

/// A component of the project, for a block: `content` defines it under `name`,
/// which doesn't start with `admin.` or `form.`. It receives the parameters of
/// the block that have the name of its own, and must give a default value to
/// what it reads from the page (`@name`), unless every page showing the block
/// holds it.
///
/// ```rust,ignore
/// component::own("shop.component.stock", include_str!("../components/stock.html"))
/// ```
#[must_use]
pub fn own(name: &str, content: &str) -> Part {
    Part(Kind::Own {
        name: name.to_string(),
        content: content.to_string(),
    })
}

/// A component of the project an [`own`] already defines, in this block or
/// in another.
#[must_use]
pub fn named(name: &str) -> Part {
    Part(Kind::Named(name.to_string()))
}

/// A block of the registry.
#[doc(hidden)]
#[derive(Clone, Debug)]
pub struct BlockEntry {
    pub(crate) frame: Component,
    parts: Vec<Part>,
    required: Vec<Part>,
}

impl BlockEntry {
    pub(crate) fn of(key: impl BlockKey) -> Self {
        Self {
            frame: key.component(),
            parts: key.parts(),
            required: key.required(),
        }
    }
}

impl Replacements {
    /// `block` made of `parts`, in place of Runique's composition.
    pub(crate) fn compose(&mut self, block: BlockEntry, parts: Vec<Part>) {
        self.composed.push((block, parts));
    }

    /// The components of the project the blocks define, those of the models
    /// included: name and content.
    pub(crate) fn own_components(&self) -> impl Iterator<Item = (&str, &str)> {
        let composed = self.composed.iter();
        #[cfg(feature = "admin")]
        let composed = composed.chain(self.models.iter().flat_map(|(_, model)| &model.composed));
        composed
            .flat_map(|(_, parts)| parts)
            .filter_map(|part| match &part.0 {
                Kind::Own { name, content } => Some((name.as_str(), content.as_str())),
                _ => None,
            })
    }

    /// The composition of `block`: the project's, else Runique's.
    fn parts_of<'a>(&'a self, block: &'a BlockEntry) -> &'a [Part] {
        self.composed
            .iter()
            .find(|(composed, _)| composed.frame.name == block.frame.name)
            .map_or(&block.parts, |(_, parts)| parts)
    }

    /// Before the blocks are written: each composed once, of components that
    /// exist, the ones it needs included. `blocks` are Runique's.
    pub(super) fn check_compositions(&self, blocks: &[BlockEntry]) -> Result<(), String> {
        let mut own = HashSet::new();
        for (name, content) in self.own_components() {
            if RESERVED.iter().any(|prefix| name.starts_with(prefix)) {
                return Err(tf(error::COMPONENT_NAME_RESERVED, &[name]));
            }
            if !own.insert(name) {
                return Err(tf(error::COMPONENT_DEFINED_TWICE, &[name]));
            }
            if !defines(content, name) {
                return Err(tf(error::COMPONENT_NOT_DEFINED, &[name, name]));
            }
        }

        self.check_composed(blocks, self, &own)
    }

    /// Each block composed once, of components that exist, in none of its own.
    /// `everywhere` is what its pages show, `own` the project's components.
    pub(super) fn check_composed(
        &self,
        blocks: &[BlockEntry],
        everywhere: &Replacements,
        own: &HashSet<&str>,
    ) -> Result<(), String> {
        let mut composed = HashSet::new();
        for (block, parts) in &self.composed {
            let key = key_of(&block.frame);
            if !composed.insert(block.frame.name) {
                return Err(tf(error::BLOCK_COMPOSED_TWICE, &[key]));
            }
            for part in parts {
                if let Kind::Named(name) = &part.0
                    && !own.contains(name.as_str())
                {
                    return Err(tf(error::BLOCK_COMPONENT_UNKNOWN, &[key, name]));
                }
            }
            for needed in block.required.iter().map(Part::name) {
                if !parts.iter().any(|part| part.name() == needed) {
                    return Err(tf(error::BLOCK_COMPONENT_REQUIRED, &[key, needed]));
                }
            }
            if everywhere.reaches(blocks, block, block.frame.name, &mut HashSet::new()) {
                return Err(tf(error::BLOCK_IN_ITSELF, &[key]));
            }
        }
        Ok(())
    }

    /// Whether the block named `target` is somewhere in `block`.
    fn reaches(
        &self,
        blocks: &[BlockEntry],
        block: &BlockEntry,
        target: &str,
        seen: &mut HashSet<&'static str>,
    ) -> bool {
        self.parts_of(block)
            .iter()
            .filter_map(|part| blocks.iter().find(|b| b.frame.name == part.name()))
            .any(|inner| {
                inner.frame.name == target
                    || (seen.insert(inner.frame.name) && self.reaches(blocks, inner, target, seen))
            })
    }

    /// The template of each of the `blocks`: its frame, the project's or
    /// Runique's, with the calls of its components in place of the marker.
    /// `components` are the others Runique has.
    pub(super) fn write_blocks(
        &self,
        components: &[Component],
        blocks: &[BlockEntry],
    ) -> Result<Vec<(Component, String)>, String> {
        self.write_blocks_of(self, components, blocks)
    }

    /// The same for the pages of a model, `whole` being all the project changed.
    pub(super) fn write_blocks_of(
        &self,
        whole: &Replacements,
        components: &[Component],
        blocks: &[BlockEntry],
    ) -> Result<Vec<(Component, String)>, String> {
        if blocks.is_empty() {
            return Ok(Vec::new());
        }
        let signatures = signatures(
            components
                .iter()
                .chain(blocks.iter().map(|block| &block.frame))
                // Every version takes what Runique passes to its own.
                .map(|component| {
                    if whole.chosen_by_model(component) {
                        component.content
                    } else {
                        self.content_of(component)
                    }
                })
                .chain(whole.own_components().map(|(_, content)| content)),
        )?;
        blocks
            .iter()
            .map(|block| Ok((block.frame, self.write_block(block, &signatures)?)))
            .collect()
    }

    fn write_block(&self, block: &BlockEntry, signatures: &Tera) -> Result<String, String> {
        let content = self.content_of(&block.frame);
        let markers: Vec<_> = tags(content)
            .filter(|tag| tag.text == MARKER)
            .map(|tag| tag.at)
            .collect();
        let [marker] = markers.as_slice() else {
            return Err(tf(error::BLOCK_MARKER, &[key_of(&block.frame), MARKER]));
        };
        let frame =
            signature(content, block.frame.name)?.ok_or_else(|| not_defined(&block.frame))?;

        let mut calls = Vec::new();
        for part in self.parts_of(block) {
            let name = part.name();
            let info = signatures
                .get_component_definition(name)
                .ok_or_else(|| tf(error::COMPONENT_NOT_DEFINED, &[name, name]))?;
            // Runique's own read texts only its pages hold; the project's are
            // on every page the block is on.
            if !matches!(part.0, Kind::Runique(_)) {
                check_implicits(block, &frame, &info)?;
            }
            calls.push(call(block, &frame, &info)?);
        }
        // On one line: an error in the frame keeps the line of its source.
        Ok(format!(
            "{}{}{}",
            &content[..marker.start],
            calls.join(" "),
            &content[marker.end..]
        ))
    }
}

/// The signature of the component `name`, that `content` defines.
pub(crate) fn signature(content: &str, name: &str) -> Result<Option<ComponentInfo>, String> {
    Ok(signatures(std::iter::once(content))?.get_component_definition(name))
}

/// The components `contents` define, their bodies left out: their signatures,
/// before anything they call is loaded.
fn signatures<'a>(contents: impl Iterator<Item = &'a str>) -> Result<Tera, String> {
    let heads: Vec<(String, String)> = contents
        .flat_map(definitions)
        .map(|definition| {
            let empty = format!("{}{{% endcomponent %}}", definition.head);
            (definition.name, empty)
        })
        .collect();
    let mut tera = Tera::default();
    tera.add_raw_templates(heads).map_err(|e| e.to_string())?;
    Ok(tera)
}

/// What the frame has under `name`, where its marker is: `None` when it has
/// nothing, else the type it declares. The variable of the loop the marker is
/// in counts, named by the metadata of the frame: `{"loop": "entry"}`.
fn given(frame: &ComponentInfo, name: &str) -> Option<Option<ComponentArgType>> {
    if frame.metadata().get("loop").and_then(Value::as_str) == Some(name) {
        return Some(Some(ComponentArgType::Map));
    }
    let arg = frame.args().iter().find(|arg| arg.name() == name)?;
    // `none` by default: Tera refuses it for a typed parameter.
    let nullable = arg.default().is_some_and(Value::is_none);
    Some(arg.arg_type().filter(|_| !nullable))
}

fn type_name(typ: Option<ComponentArgType>) -> &'static str {
    typ.map_or("any", |typ| typ.as_str())
}

/// The call of `part` in the frame: what the frame has under the names of its
/// parameters. An implicit one is found by Tera, never passed.
fn call(block: &BlockEntry, frame: &ComponentInfo, part: &ComponentInfo) -> Result<String, String> {
    let key = key_of(&block.frame);
    let mut call = format!("{{{{ <{}", part.name());
    let mut missing: Vec<&ComponentArg> = Vec::new();
    for arg in part.args().iter().filter(|arg| !arg.is_implicit()) {
        let Some(passed) = given(frame, arg.name()) else {
            if arg.is_required() {
                missing.push(arg);
            }
            continue;
        };
        if let Some(typ) = arg.arg_type()
            && !takes(typ, passed)
        {
            return Err(tf(
                error::BLOCK_COMPONENT_TYPE,
                &[
                    key,
                    part.name(),
                    arg.name(),
                    typ.as_str(),
                    type_name(passed),
                ],
            ));
        }
        call.push(' ');
        call.push_str(arg.name());
    }
    if !missing.is_empty() {
        return Err(tf(
            error::BLOCK_COMPONENT_PARAM,
            &[key, part.name(), &names(missing.into_iter())],
        ));
    }
    call.push_str(" /> }}");
    Ok(call)
}

/// The implicit parameters of a component of the project: found on a page, in
/// the frame, or given a default value.
fn check_implicits(
    block: &BlockEntry,
    frame: &ComponentInfo,
    part: &ComponentInfo,
) -> Result<(), String> {
    let mut not_found: Vec<&ComponentArg> = Vec::new();
    for arg in part.args().iter().filter(|arg| arg.is_implicit()) {
        let page = (block.frame.implicit)(arg.name());
        let found = given(frame, arg.name());
        if arg.default().is_none() && found.is_none() && page.is_none() {
            not_found.push(arg);
            continue;
        }
        let passed = found.or(page.map(|implicit| implicit.arg_type));
        if let (Some(typ), Some(passed)) = (arg.arg_type(), passed)
            && !takes(typ, passed)
        {
            return Err(tf(
                error::COMPONENT_PARAM_TYPE,
                &[part.name(), arg.name(), typ.as_str(), type_name(passed)],
            ));
        }
    }
    if not_found.is_empty() {
        return Ok(());
    }
    Err(tf(
        error::COMPONENT_PARAM_NOT_PASSED,
        &[part.name(), &names(not_found.into_iter())],
    ))
}
