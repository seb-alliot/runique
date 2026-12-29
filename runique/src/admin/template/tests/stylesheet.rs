use super::*;
use crate::{
    component::{
        ComponentKey, Replacements,
        keys::admin::{Block, Component as Key},
    },
    config::RuniqueConfig,
    templates::loader::TemplateLoader,
};

/// The sheets of `page` for `model`, `runique:` or `site:` before each.
fn paths(components: Replacements, page: Page, model: Option<&str>, site: &StrMap) -> Vec<String> {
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
