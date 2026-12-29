use std::collections::BTreeSet;

use tera::ComponentArgType;

use super::*;
use crate::auth::constants::resource_key::GROUPS;
use crate::{
    admin::template::keys,
    component::{ComponentKey, Replacements, keys::admin::Component},
    templates::loader::TemplateLoader,
};

fn config(components: Replacements) -> RuniqueConfig {
    RuniqueConfig {
        components,
        ..Default::default()
    }
}

fn trial(components: Replacements, all: bool) -> Result<(), String> {
    let config = config(components);
    let loaded = TemplateLoader::init(&config, Default::default()).unwrap();
    let calls = Calls::of(&config.components)?;
    Trial::of(
        &AdminStaging::new(),
        &config,
        &PageSheets::default(),
        &calls,
        all,
    )?
    .run(&loaded)
}

fn replaced(key: impl ComponentKey, body: &str) -> Replacements {
    let mut components = Replacements::default();
    let content = format!(
        "{{% component {}(...rest) %}}{body}{{% endcomponent %}}",
        key.name()
    );
    components.add(key.component(), &content);
    components
}

/// The samples are what the pages of Runique expect.
#[test]
fn every_page_of_runique_renders_with_its_samples() {
    assert_eq!(trial(Replacements::default(), true), Ok(()));
}

/// `PAGE_KEYS` is exact: each page holds the keys said, with their type,
/// and no other.
#[test]
fn each_page_holds_its_keys() {
    let admin = AdminStaging::new();
    let config = config(Replacements::default());
    let sheets = PageSheets::default();
    let samples = Samples {
        admin: &admin,
        config: &config,
        sheets: &sheets,
        site: &admin.site,
        paths: AdminPaths::new("/admin"),
    };
    let mut dump = Tera::default();
    dump.add_raw_template(
        "keys",
        "{% for key, value in __tera_context %}{{ key }} {% endfor %}",
    )
    .unwrap();
    for page in Page::ALL {
        for model in samples.models_of(page) {
            for full in [true, false] {
                let context = samples.page(page, model, full).unwrap();
                let found = dump.render("keys", &context).unwrap();
                let found: BTreeSet<&str> = found.split_whitespace().collect();
                let said: BTreeSet<&str> = keys::of(page).map(|(key, _)| key).collect();
                assert_eq!(found, said, "{page:?}");
                for (key, arg_type) in keys::of(page) {
                    let value = context.get(key).unwrap();
                    let fits = match arg_type {
                        Some(ComponentArgType::String) => value.is_string(),
                        Some(ComponentArgType::Bool) => value.is_bool(),
                        Some(ComponentArgType::Integer) => value.is_number(),
                        Some(ComponentArgType::Array) => value.is_array(),
                        Some(ComponentArgType::Map) => value.is_map(),
                        _ => true,
                    };
                    assert!(fits, "{page:?}: {key}");
                }
            }
        }
    }
}

#[test]
fn a_component_that_fails_is_named_with_its_page() {
    let components = replaced(Component::StatCard, "{{ rest.nothing.at_all }}");
    let refusal = trial(components, false).unwrap_err();
    for part in ["Component::StatCard", "admin/dashboard.html"] {
        assert!(refusal.contains(part), "{refusal}");
    }

    let mail = replaced(Component::EmailReset, "{{ rest.nothing.at_all }}");
    let refusal = trial(mail, false).unwrap_err();
    assert!(refusal.contains("Component::EmailReset"), "{refusal}");
}

/// What only an empty page shows is tried too.
#[test]
fn a_component_of_an_empty_page_is_tried() {
    let components = replaced(Component::EmptyState, "{{ rest.nothing.at_all }}");
    let refusal = trial(components, false).unwrap_err();
    assert!(refusal.contains("Component::EmptyState"), "{refusal}");
}

#[test]
fn a_model_is_tried_on_its_own_pages() {
    let mut components = Replacements::default();
    components.add_model(
        GROUPS,
        replaced(Component::RowMenu, "{{ rest.nothing.at_all }}"),
    );
    let refusal = trial(components, false).unwrap_err();
    for part in ["Component::RowMenu (groups)", "admin/list.html (groups)"] {
        assert!(refusal.contains(part), "{refusal}");
    }
}

/// Only the pages showing what changed are rendered.
#[test]
fn an_untouched_page_is_not_tried() {
    let config = config(replaced(Component::LoginForm, ""));
    let calls = Calls::of(&config.components).unwrap();
    let admin = AdminStaging::new();
    let trial = Trial::prepare(&admin, &config, &PageSheets::default(), &calls).unwrap();
    let templates: Vec<&str> = trial.0.iter().map(|rendering| rendering.template).collect();
    assert_eq!(templates, ["admin/login.html", "admin/login.html"]);
}

#[test]
fn the_component_named_first_is_the_culprit() {
    let changed = [
        ("admin.component.filter_group", "Group"),
        ("admin.component.filter_groups", "Groups"),
    ]
    .map(|(name, label)| (name.to_string(), label.to_string()));
    let report = "error --> admin.component.filter_groups:3:1 called from page.html:2:1";
    assert_eq!(failing_component(report, &changed), "Groups");
    let report = "error --> admin.component.filter_group:3:1, admin.component.filter_groups:1";
    assert_eq!(failing_component(report, &changed), "Group");
    assert_eq!(
        failing_component("error --> page.html", &changed),
        "Group, Groups"
    );
}
