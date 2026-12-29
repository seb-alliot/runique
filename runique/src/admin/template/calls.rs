//! Which components each page shows, read from the templates: the page, what it
//! extends and includes, then the components called from one another. A
//! component a file of the project defines is unknown here, and left aside.
use std::collections::HashSet;

use runique_i18n::keys::framework::build::error;

use super::Page;
use crate::{
    admin::builder::site::AdminSite,
    component::{Component, Replacements, Version, Written, key_of, parse::source},
    templates::constants::ADMIN_TEMPLATES,
    translation::tf,
};

/// The components of the admin, as Tera loads them.
pub(crate) struct Calls {
    written: Vec<Written>,
    /// The project's own, called by the blocks: name and content.
    own: Vec<(String, String)>,
}

/// A component a page shows.
#[derive(Clone, Copy)]
pub(crate) enum Shown<'a> {
    Runique(&'a Written),
    /// The project's own, by its name.
    Own(&'a str),
}

impl Shown<'_> {
    /// The name its template defines.
    pub(crate) fn name(&self) -> &str {
        match self {
            Shown::Runique(written) => &written.name,
            Shown::Own(name) => name,
        }
    }
}

/// What is left to visit, and what was found.
struct Visit<'a> {
    model: Option<&'a str>,
    seen: HashSet<String>,
    found: Vec<Shown<'a>>,
}

impl Calls {
    pub(crate) fn of(components: &Replacements) -> Result<Self, String> {
        Ok(Self {
            written: components.written()?,
            own: components
                .own_components()
                .map(|(name, content)| (name.to_string(), content.to_string()))
                .collect(),
        })
    }

    /// The components of Runique, one per version.
    pub(crate) fn written(&self) -> &[Written] {
        &self.written
    }

    /// The components `page` shows for `model`, in the order it calls them.
    pub(crate) fn shown_on<'a>(&'a self, page: Page, model: Option<&'a str>) -> Vec<Shown<'a>> {
        let mut visit = Visit {
            model,
            seen: HashSet::new(),
            found: Vec::new(),
        };
        self.visit_template(page.template(), &mut visit);
        visit.found
    }

    fn visit_template<'a>(&'a self, name: &str, visit: &mut Visit<'a>) {
        let Some((_, content)) = ADMIN_TEMPLATES.iter().find(|(known, _)| *known == name) else {
            return;
        };
        for template in source::templates(content) {
            self.visit_template(&template, visit);
        }
        self.visit_calls(content, visit);
    }

    fn visit_calls<'a>(&'a self, content: &str, visit: &mut Visit<'a>) {
        for name in source::calls(content) {
            if !visit.seen.insert(name.clone()) {
                continue;
            }
            if let Some(written) = self.version_of(&name, visit.model) {
                visit.found.push(Shown::Runique(written));
                self.visit_calls(&written.content, visit);
            } else if let Some((name, content)) = self.own.iter().find(|(own, _)| *own == name) {
                visit.found.push(Shown::Own(name));
                self.visit_calls(content, visit);
            }
        }
    }

    /// The version of the component `name` the pages of `model` show.
    fn version_of(&self, name: &str, model: Option<&str>) -> Option<&Written> {
        let versions = || {
            self.written
                .iter()
                .filter(move |written| written.component.name == name)
        };
        versions()
            .find(|written| matches!(&written.version, Version::Model(of) if Some(of.as_str()) == model))
            .or_else(|| versions().find(|written| written.version == Version::Common))
    }

    /// Whether `page` shows `component` for `model`.
    fn shows(&self, page: Page, model: &str, component: &Component) -> bool {
        self.shown_on(page, Some(model)).iter().any(
            |shown| matches!(shown, Shown::Runique(written) if written.component.name == component.name),
        )
    }

    /// What a model changed shows on one of its pages, and not only on its
    /// row's page when a declared route replaces it (`replaced`).
    pub(crate) fn check_models(
        &self,
        components: &Replacements,
        site: &AdminSite,
        replaced: &HashSet<&str>,
    ) -> Result<(), String> {
        let accounts = site.accounts_key();
        for (model, changed) in components.model_changes() {
            for component in changed {
                let pages: Vec<Page> = Page::ALL
                    .into_iter()
                    .filter(|page| page.is_of(model, accounts))
                    .filter(|page| self.shows(*page, model, &component))
                    .collect();
                if pages.is_empty() {
                    return Err(tf(
                        error::ADMIN_OVERRIDE_GLOBAL_PAGE,
                        &[model, key_of(&component)],
                    ));
                }
                if pages == [Page::Detail] && replaced.contains(model) {
                    return Err(tf(
                        error::ADMIN_VIEW_REPLACED_TWICE,
                        &[model, key_of(&component)],
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/calls.rs"]
mod tests;
