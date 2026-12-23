//! The stylesheets each admin page loads, all in its `<head>`: the layout's,
//! then those the components it shows ask for in their metadata
//! (`{"css": "css/list.css"}`, or several in an array).
use std::collections::{BTreeSet, HashMap};

use runique_i18n::keys::framework::build::error;
use serde::Serialize;
use tera::{ComponentInfo, Tera, Value};
use tracing::Level;

use super::{
    Page,
    calls::{Calls, Shown},
};
use crate::{
    component, templates::static_tera::asset_url, translation::tf, utils::aliases::StrMap,
};

/// The variables every other sheet reads (`:root` and the light theme).
const VARIABLES: &str = "css/admin/variables.css";

/// The layout's sheets, in their order.
const LAYOUT: [&str; 6] = [
    "css/normalize/normalize.css",
    VARIABLES,
    "css/admin/layout.css",
    "css/admin/components.css",
    "css/admin/buttons.css",
    "css/admin/forms.css",
];

/// The login's, outside the layout.
const LOGIN: [&str; 6] = [
    VARIABLES,
    "css/admin/layout.css",
    "css/admin/components.css",
    "css/admin/buttons.css",
    "css/admin/forms.css",
    "css/admin/login.css",
];

/// A sheet, by its path under one of the two static folders.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Sheet {
    Runique(String),
    /// Under the project's.
    Site(String),
}

/// The paths the metadata of a component names; `None` when it names none.
fn css_of(info: &ComponentInfo) -> Option<Vec<String>> {
    let css = info.metadata().get("css")?;
    let paths = match css.as_array() {
        Some(paths) => paths.iter().filter_map(Value::as_str).collect(),
        None => css.as_str().into_iter().collect::<Vec<_>>(),
    };
    Some(
        paths
            .into_iter()
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .collect(),
    )
}

/// The sheets of a component `page` shows. A replacement naming none keeps
/// Runique's, `""` drops it; one naming Runique's own path, as a copy of its
/// component does, means Runique's, unless the project has a file there.
fn sheets_of(shown: Shown<'_>, loaded: &Tera, site: &StrMap) -> Result<Vec<Sheet>, String> {
    let given = loaded
        .get_component_definition(shown.name())
        .as_ref()
        .and_then(css_of);
    let written = match shown {
        Shown::Own(_) => {
            return Ok(given
                .unwrap_or_default()
                .into_iter()
                .map(Sheet::Site)
                .collect());
        }
        Shown::Runique(written) => written,
    };
    let runique = component::signature(written.component.content, written.component.name)?
        .as_ref()
        .and_then(css_of)
        .unwrap_or_default();
    let given = match given {
        Some(given) if written.replaced => given,
        _ => return Ok(runique.into_iter().map(Sheet::Runique).collect()),
    };
    Ok(given
        .into_iter()
        .map(|path| {
            if runique.contains(&path) && !site.contains_key(&path) {
                Sheet::Runique(path)
            } else {
                Sheet::Site(path)
            }
        })
        .collect())
}

/// The sheets `page` loads for `model`, in order, each once.
fn sheets(
    page: Page,
    model: Option<&str>,
    calls: &Calls,
    loaded: &Tera,
    site: &StrMap,
) -> Result<Vec<Sheet>, String> {
    let base: &[&str] = if page == Page::Login { &LOGIN } else { &LAYOUT };
    let mut out: Vec<Sheet> = base
        .iter()
        .map(|path| Sheet::Runique(path.to_string()))
        .collect();
    for shown in calls.shown_on(page, model) {
        for sheet in sheets_of(shown, loaded, site)? {
            if !out.contains(&sheet) {
                out.push(sheet);
            }
        }
    }
    Ok(out)
}

/// A stylesheet as the `<head>` writes it: its URL, built as `{% static %}`
/// builds it, and its integrity when the file was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ServedStylesheet {
    pub href: String,
    pub integrity: Option<String>,
}

/// Where each static folder is served, and the hashes of its files.
pub(crate) struct Statics<'a> {
    pub site_url: &'a str,
    pub site: &'a StrMap,
    pub runique_url: &'a str,
    pub runique: &'a StrMap,
    /// The cache-busting token both folders' URLs carry.
    pub version: &'a str,
}

/// Every page's sheets, for every model (`""` for none), integrity looked up
/// once at boot.
#[derive(Clone, Debug, Default)]
pub struct PageSheets(HashMap<(Page, String), Vec<ServedStylesheet>>);

impl PageSheets {
    /// Resolves and hashes every page's sheets, for each of the `models`, by
    /// key. `loaded` holds every component. A project's sheet not found under
    /// its static (a typo, a path outside it) refuses the boot: served without
    /// its integrity, or not at all, it would go unnoticed.
    pub(crate) fn build(
        calls: &Calls,
        loaded: &Tera,
        models: &[&'static str],
        statics: &Statics,
    ) -> Result<Self, String> {
        // Runique's own sheets that aren't on disk: the admin would be served
        // without its style (a `STATIC_RUNIQUE_PATH` that doesn't hold them).
        let mut missing = BTreeSet::new();
        let mut serve = |sheet: Sheet| -> Result<ServedStylesheet, String> {
            match sheet {
                Sheet::Runique(path) => {
                    let integrity = statics.runique.get(&path).cloned();
                    let href = asset_url(statics.runique_url, &path, statics.version);
                    if integrity.is_none() {
                        missing.insert(path);
                    }
                    Ok(ServedStylesheet { href, integrity })
                }
                Sheet::Site(path) => {
                    let Some(hash) = statics.site.get(&path) else {
                        return Err(tf(error::ADMIN_STYLESHEET_MISSING, &[&path]));
                    };
                    Ok(ServedStylesheet {
                        href: asset_url(statics.site_url, &path, statics.version),
                        integrity: Some(hash.clone()),
                    })
                }
            }
        };
        let mut all = HashMap::new();
        for page in Page::ALL {
            let of_models = models.iter().copied().map(Some);
            let of_models = of_models.filter(|_| page.per_model());
            for model in std::iter::once(None).chain(of_models) {
                let served = sheets(page, model, calls, loaded, statics.site)?
                    .into_iter()
                    .map(&mut serve)
                    .collect::<Result<Vec<_>, _>>()?;
                all.insert((page, model.unwrap_or_default().to_string()), served);
            }
        }
        if !missing.is_empty() {
            // Never silent: every admin page would load unstyled.
            crate::runique_log!(
                crate::log::log_level!(builder.statics).unwrap_or(Level::WARN),
                sheets = ?missing,
                "{}", crate::translation::t(runique_i18n::keys::admin::log::BOOT_STYLESHEETS_MISSING)
            );
        }
        Ok(Self(all))
    }

    /// The same sheets served without their hashes: in development, a sheet
    /// being edited must load.
    pub(crate) fn without_integrity(mut self) -> Self {
        for sheet in self.0.values_mut().flatten() {
            sheet.integrity = None;
        }
        self
    }

    /// The sheets of `page` for model `key` (`""` for none).
    pub(crate) fn of(&self, page: Page, key: &str) -> &[ServedStylesheet] {
        self.0
            .get(&(page, key.to_string()))
            .or_else(|| self.0.get(&(page, String::new())))
            .map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        component::{
            ComponentKey, Replacements,
            admin::{Block, Component as Key},
        },
        config::RuniqueConfig,
        templates::loader::TemplateLoader,
    };

    /// The sheets of `page` for `model`, `runique:` or `site:` before each.
    fn paths(
        components: Replacements,
        page: Page,
        model: Option<&str>,
        site: &StrMap,
    ) -> Vec<String> {
        let mut config = RuniqueConfig::default();
        config.static_files.templates_dir.clear();
        config.components = components;
        let loaded = TemplateLoader::init(&config, Default::default()).unwrap();
        let calls = Calls::of(&config.components).unwrap();
        sheets(page, model, &calls, &loaded, site)
            .unwrap()
            .into_iter()
            .map(|sheet| match sheet {
                Sheet::Runique(path) => format!("runique:{path}"),
                Sheet::Site(path) => format!("site:{path}"),
            })
            .collect()
    }

    fn of_runique(page: Page) -> Vec<String> {
        paths(Replacements::default(), page, None, &StrMap::new())
    }

    #[test]
    fn a_page_loads_the_layout_then_the_sheets_of_its_blocks_once_each() {
        let own = |page: Page| of_runique(page).split_off(LAYOUT.len());
        let admin = |name: &str| format!("runique:css/admin/blocks/{name}.css");
        let layout: Vec<String> = LAYOUT
            .iter()
            .map(|path| format!("runique:{path}"))
            .collect();
        for (page, blocks) in [
            (Page::Dashboard, vec!["dashboard"]),
            (Page::List, vec!["list"]),
            (Page::Create, vec![]),
            (Page::Edit, vec![]),
            (Page::Detail, vec!["detail", "rights"]),
            (Page::History, vec![]),
            (Page::HistoryDiff, vec![]),
            (Page::Rights, vec!["rights"]),
            (Page::Transfer, vec!["transfer"]),
        ] {
            assert_eq!(of_runique(page)[..LAYOUT.len()], layout, "{page:?}");
            let blocks: Vec<String> = blocks.into_iter().map(admin).collect();
            assert_eq!(own(page), blocks, "{page:?}");
        }
        assert_eq!(of_runique(Page::Login).len(), LOGIN.len());
    }

    #[test]
    fn a_replacement_brings_its_sheet_or_keeps_runiques() {
        let mut site = StrMap::new();
        let list = "runique:css/admin/blocks/list.css".to_string();
        let mut silent = Replacements::default();
        silent.add(
            Key::Badge.component(),
            "{% component admin.component.badge(...rest) %}{% endcomponent %}",
        );
        assert_eq!(
            paths(silent, Page::List, None, &site),
            of_runique(Page::List)
        );

        let copied = r#""css/admin/blocks/list.css""#;
        for (css, expected) in [
            (r#""""#, vec![]),
            (r#""css/mine.css""#, vec!["site:css/mine.css".to_string()]),
            (
                r#"["css/a.css", "css/b.css"]"#,
                vec!["site:css/a.css".to_string(), "site:css/b.css".to_string()],
            ),
            (copied, vec![list]),
        ] {
            let mut sheets = paths(frame(css), Page::List, None, &site);
            assert_eq!(sheets.split_off(LAYOUT.len()), expected, "{css}");
        }
        // The project has a file of the same path: its own.
        site.insert("css/admin/blocks/list.css".into(), "sha384-x".into());
        let sheets = paths(frame(copied), Page::List, None, &site);
        assert_eq!(sheets.last().unwrap(), "site:css/admin/blocks/list.css");
    }

    /// Runique's table of a list, its metadata naming `css`.
    fn frame(css: &str) -> Replacements {
        let block = Block::ListTable.component();
        let content = block.content.replace(r#""css/admin/blocks/list.css""#, css);
        assert!(content.contains(css), "{content}");
        let mut components = Replacements::default();
        components.add(block, &content);
        components
    }

    #[test]
    fn a_models_sheet_only_reaches_its_own_pages() {
        let mut components = Replacements::default();
        components.add_model("notes", frame(r#""css/notes.css""#));
        let none = StrMap::new();
        let of = |model| paths(components.clone(), Page::List, model, &none);
        assert!(of(Some("notes")).contains(&"site:css/notes.css".to_string()));
        assert_eq!(of(Some("bare")), of_runique(Page::List));
    }

    #[test]
    fn a_projects_sheet_outside_its_static_refuses_the_boot() {
        let mut config = RuniqueConfig::default();
        config.static_files.templates_dir.clear();
        config.components = frame(r#""../secret.css""#);
        let loaded = TemplateLoader::init(&config, Default::default()).unwrap();
        let calls = Calls::of(&config.components).unwrap();
        let runique = StrMap::new();
        let build = |site: &StrMap| {
            let statics = Statics {
                site_url: "/static",
                site,
                runique_url: "/runique/static",
                runique: &runique,
                version: "v1",
            };
            PageSheets::build(&calls, &loaded, &["notes"], &statics)
        };
        let refusal = build(&StrMap::new()).unwrap_err();
        assert!(refusal.contains("../secret.css"), "{refusal}");

        let mut site = StrMap::new();
        site.insert("../secret.css".into(), "sha384-x".into());
        let built = build(&site).unwrap();
        let list = built.of(Page::List, "notes");
        let mine = list.last().unwrap();
        assert!(mine.href.starts_with("/static/") && mine.href.ends_with("?v=v1"));
        assert_eq!(mine.integrity.as_deref(), Some("sha384-x"));
        assert!(list[0].href.starts_with("/runique/static/css/"), "{list:?}");
        // A page about no model, and a model it doesn't know, take the common ones.
        assert!(!built.of(Page::Dashboard, "").is_empty());
        assert_eq!(built.of(Page::List, "other"), built.of(Page::List, ""));
    }
}
