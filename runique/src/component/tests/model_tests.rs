//! What a model changes on its own pages: which version each page shows.
use runique_i18n::keys::framework::build::error;
use serde_json::{Value, json};
use tera::{Context, Tera};

use crate::component::{
    BlockEntry, ComponentKey, Replacements, Version,
    keys::admin::{Block, Component},
    own,
};
use crate::{config::RuniqueConfig, templates::loader::TemplateLoader, translation::tf};

const BADGE: &str = "component::keys::admin::Component::Badge";

/// A badge writing `text` around its label.
fn badge(text: &str) -> String {
    format!(
        "{{% component admin.component.badge(label: string, ...rest) %}}{text}:{{{{ label }}}}{{% endcomponent %}}"
    )
}

fn replacing(key: impl ComponentKey, content: &str) -> Replacements {
    let mut changes = Replacements::default();
    changes.add(key.component(), content);
    changes
}

fn load(project: &Replacements) -> Tera {
    let config = RuniqueConfig {
        dev: true,
        components: project.clone(),
        ..Default::default()
    };
    TemplateLoader::init(&config, Default::default()).unwrap()
}

/// The checks of the startup.
fn check(project: &Replacements) -> Result<(), String> {
    project.check_contents()?;
    let loaded = load(project);
    project.check_signatures(&load(&Replacements::default()), &loaded)?;
    project.check_bodies(&loaded)
}

/// `name` on a page of `model`, or on one about none.
fn html(tera: &Tera, name: &str, args: Value, body: Option<&str>, model: Option<&str>) -> String {
    let mut page = Context::new();
    page.insert("admin_base_back_to_site", "back");
    if let Some(model) = model {
        page.insert("current_resource", model);
    }
    let args = Context::from_serialize(&args).unwrap();
    tera.render_component_with_implicits(name, &args, &page, body, true)
        .unwrap()
}

#[test]
fn nothing_is_written_twice_without_a_model() {
    let written = Replacements::default().written().unwrap();
    assert!(
        written
            .iter()
            .all(|written| written.version == Version::Common
                && !written.changed
                && written.name == written.component.name)
    );
}

#[test]
fn a_page_shows_the_version_of_its_model() {
    let mut project = replacing(Component::Badge, &badge("all"));
    project.add_model("notes", replacing(Component::Badge, &badge("notes")));
    project.add_model("users", replacing(Component::Badge, &badge("users")));
    assert_eq!(check(&project), Ok(()));
    let tera = load(&project);
    for (model, expected) in [
        (Some("notes"), "notes:x"),
        (Some("users"), "users:x"),
        (Some("other"), "all:x"),
        (None, "all:x"),
    ] {
        let args = json!({"label": "x"});
        let shown = html(&tera, "admin.component.badge", args, None, model);
        assert_eq!(shown, expected, "{model:?}");
    }
}

#[test]
fn the_models_without_their_own_keep_runiques() {
    let mut project = Replacements::default();
    project.add_model("notes", replacing(Component::Badge, &badge("notes")));
    let args = json!({"label": "x", "kind": "green"});
    let name = "admin.component.badge";
    assert_eq!(
        html(&load(&project), name, args.clone(), None, Some("other")),
        html(&load(&Replacements::default()), name, args, None, None)
    );
}

#[test]
fn the_body_of_a_component_reaches_every_version() {
    let content = "{% component admin.component.empty_state(title: string, ...rest) %}{{ title }}{% if body %}[{{ body }}]{% endif %}{% endcomponent %}";
    let mut project = Replacements::default();
    project.add_model("notes", replacing(Component::EmptyState, content));
    let tera = load(&project);
    let shown = |body, model| {
        html(
            &tera,
            "admin.component.empty_state",
            json!({"title": "t"}),
            body,
            Some(model),
        )
    };
    assert_eq!(shown(Some("<b>"), "notes"), "t[<b>]");
    assert_eq!(shown(None, "notes"), "t");
    assert!(shown(Some("<b>"), "other").contains("<b>"));
}

/// Two keys that read the same as a name stay two versions.
#[test]
fn two_keys_alike_keep_their_own_version() {
    let mut project = Replacements::default();
    project.add_model("a-b", replacing(Component::Badge, &badge("one")));
    project.add_model("a_b", replacing(Component::Badge, &badge("two")));
    let tera = load(&project);
    for (model, expected) in [("a-b", "one:x"), ("a_b", "two:x")] {
        let args = json!({"label": "x"});
        assert_eq!(
            html(&tera, "admin.component.badge", args, None, Some(model)),
            expected
        );
    }
}

/// The components a model gives a block go into the frame every model shares.
#[test]
fn a_model_composes_a_block_in_the_common_frame() {
    let frame = "{% component admin.block.topbar(nav: map, user: map) %}<p>{% components %}</p>{% endcomponent %}";
    let mut project = replacing(Block::Topbar, frame);
    let mut notes = Replacements::default();
    let stock =
        "{% component shop.component.stock(nav: map) %}<i>{{ nav.site }}</i>{% endcomponent %}";
    notes.compose(
        BlockEntry::of(Block::Topbar),
        vec![own("shop.component.stock", stock)],
    );
    project.add_model("notes", notes);
    assert_eq!(check(&project), Ok(()));
    let tera = load(&project);
    let shown = |model| {
        let args = json!({"nav": {"site": "/s", "logout": "/o"}, "user": {"username": "al"}});
        html(&tera, "admin.block.topbar", args, None, Some(model))
    };
    assert_eq!(shown("notes"), "<p><i>/s</i></p>");
}

#[test]
fn what_a_model_gives_is_checked_like_the_rest() {
    let mut twice = replacing(Component::Badge, &badge("a"));
    twice.add(Component::Badge.component(), &badge("b"));
    let mut project = Replacements::default();
    project.add_model("notes", twice);
    assert_eq!(
        check(&project),
        Err(tf(error::COMPONENT_REPLACED_TWICE, &[BADGE]))
    );

    let missing = "{% component admin.component.badge(label: string) %}{% endcomponent %}";
    let mut project = Replacements::default();
    project.add_model("notes", replacing(Component::Badge, missing));
    assert_eq!(
        check(&project),
        Err(tf(
            error::COMPONENT_PARAM_NOT_DECLARED,
            &[BADGE, "`class`, `kind`"]
        ))
    );

    let mut project = Replacements::default();
    project.add_model("notes", replacing(Component::Badge, &badge("{{ zebra }}")));
    let label = format!("{BADGE} (notes)");
    assert_eq!(
        check(&project),
        Err(tf(
            error::COMPONENT_VARIABLE_NOT_DECLARED,
            &[label.as_str(), "`zebra`"]
        ))
    );
}

#[test]
fn a_key_that_could_leave_its_string_is_refused() {
    let mut project = Replacements::default();
    project.add_model(r#"a" or true"#, replacing(Component::Badge, &badge("a")));
    assert_eq!(
        project.check_contents(),
        Err(tf(error::ADMIN_OVERRIDE_UNSAFE_CHAR, &[r#"a" or true"#]))
    );
}
