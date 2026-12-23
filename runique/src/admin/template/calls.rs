//! Which components each page shows, read from the templates: the page, what it
//! extends and includes, then the components called from one another. A
//! component a file of the project defines is unknown here, and left aside.
use std::collections::HashSet;

use runique_i18n::keys::framework::build::error;

use super::Page;
use crate::{
    admin::builder::site::AdminSite,
    component::{Component, Replacements, Version, Written, key_of, source},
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
mod tests {
    use super::*;
    use crate::component::{
        BlockEntry, ComponentKey,
        admin::{Block, Component as Key},
        form::Field,
        own,
    };

    fn names(calls: &Calls, page: Page, model: Option<&str>) -> Vec<String> {
        calls
            .shown_on(page, model)
            .iter()
            .map(|shown| shown.name().to_string())
            .collect()
    }

    fn badge(html: &str) -> String {
        format!("{{% component admin.component.badge(...rest) %}}{html}{{% endcomponent %}}")
    }

    /// Every component of the admin is on a page or in a mail: none is left
    /// that nothing shows.
    #[test]
    fn every_component_is_shown_somewhere() {
        let calls = Calls::of(&Replacements::default()).unwrap();
        let shown: HashSet<String> = Page::ALL
            .into_iter()
            .flat_map(|page| names(&calls, page, None))
            .collect();
        let mails = [Key::EmailReset.name(), Key::EmailWelcome.name()];
        let unused: Vec<&str> = calls
            .written()
            .iter()
            .map(|written| written.component.name)
            .filter(|name| name.starts_with("admin."))
            .filter(|name| !shown.contains(*name) && !mails.contains(name))
            .collect();
        assert!(unused.is_empty(), "{unused:?}");
    }

    #[test]
    fn a_page_shows_its_layout_its_blocks_and_their_components() {
        let calls = Calls::of(&Replacements::default()).unwrap();
        let list = names(&calls, Page::List, None);
        for name in [
            Block::Navbar.name(),
            Block::ListTable.name(),
            Key::ListCard.name(),
            Key::Value.name(),
        ] {
            assert!(list.iter().any(|shown| shown == name), "{name}: {list:?}");
        }
        let login = names(&calls, Page::Login, None);
        assert!(!login.iter().any(|shown| shown == Block::Navbar.name()));
    }

    #[test]
    fn a_model_shows_its_own_version_and_the_components_it_adds() {
        let mut model = Replacements::default();
        model.add(Key::Badge.component(), &badge("mine"));
        model.compose(
            BlockEntry::of(Block::ListPagination),
            vec![own(
                "shop.component.stock",
                "{% component shop.component.stock() %}{% endcomponent %}",
            )],
        );
        let mut components = Replacements::default();
        components.add_model("notes", model);
        let calls = Calls::of(&components).unwrap();

        let notes = names(&calls, Page::List, Some("notes"));
        assert!(notes.contains(&"admin.model.m0_notes.component.badge".to_string()));
        assert!(notes.contains(&"shop.component.stock".to_string()));
        let others = names(&calls, Page::List, Some("bare"));
        assert!(others.contains(&"admin.base.component.badge".to_string()));
        assert!(!others.contains(&"shop.component.stock".to_string()));
    }

    fn check(model: &str, key: impl ComponentKey, replaced: &[&str]) -> Result<(), String> {
        let mut own = Replacements::default();
        own.add(key.component(), key.component().content);
        let mut components = Replacements::default();
        components.add_model(model, own);
        Calls::of(&components)?.check_models(
            &components,
            &AdminSite::default(),
            &replaced.iter().copied().collect(),
        )
    }

    #[test]
    fn a_model_only_changes_what_its_own_pages_show() {
        assert_eq!(check("notes", Block::ListTable, &[]), Ok(()));
        assert_eq!(check("users", Block::RightsGrid, &[]), Ok(()));
        assert_eq!(check("groupes", Block::Transfer, &[]), Ok(()));
        let refused = [
            check("notes", Block::DashboardResources, &[]),
            check("notes", Block::RightsGrid, &[]),
            check("users", Block::Transfer, &[]),
            check("notes", Key::EmailReset, &[]),
            check("notes", Field::Text, &[]),
        ];
        for refusal in refused {
            assert!(refusal.unwrap_err().contains('`'));
        }
    }

    #[test]
    fn what_only_a_replaced_row_page_shows_is_refused() {
        assert_eq!(check("notes", Key::Badge, &["notes"]), Ok(()));
        assert_eq!(check("notes", Block::DetailFields, &["bare"]), Ok(()));
        let refusal = check("notes", Block::DetailFields, &["notes"]).unwrap_err();
        assert!(refusal.contains("Block::DetailFields"), "{refusal}");
    }
}
