use runique_i18n::keys::framework::build::error;
use tera::{Context, Tera};

use super::{
    ComponentKey, Replacements,
    admin::{self, implicit},
    all,
};
use crate::{config::RuniqueConfig, templates::loader::TemplateLoader, translation::tf};

const BADGE: &str = "component::admin::Component::Badge";

fn load(project: &Replacements) -> Tera {
    let config = RuniqueConfig {
        dev: true,
        components: project.clone(),
        ..Default::default()
    };
    TemplateLoader::init(&config, Default::default()).unwrap()
}

/// The startup's checks on a badge with these parameters after its own.
fn check(params: &str) -> Result<(), String> {
    let content = format!(
        "{{% component admin.component.badge(label: string, kind = \"\", class = \"\"{params}) %}}{{{{ label }}}}{{% endcomponent %}}"
    );
    let mut project = Replacements::default();
    project.add(admin::Component::Badge.component(), &content);
    project.check_contents()?;
    let loaded = load(&project);
    project.check_signatures(&load(&Replacements::default()), &loaded)?;
    project.check_bodies(&loaded)
}

#[test]
fn a_badge_keeps_its_html() {
    let tera = load(&Replacements::default());
    let html = |args: &[(&'static str, &str)]| {
        let mut context = Context::new();
        for (name, value) in args {
            context.insert(*name, value);
        }
        tera.render_component("admin.component.badge", &context, None, true)
            .unwrap()
    };
    assert_eq!(
        html(&[("label", "<b>")]),
        r#"<span class="admin-badge admin-badge--neutral">&lt;b&gt;</span>"#
    );
    assert_eq!(
        html(&[
            ("label", "a"),
            ("kind", "green"),
            ("class", "admin-list__flag")
        ]),
        r#"<span class="admin-badge admin-list__flag admin-badge--green">a</span>"#
    );
}

/// Runique's own admin components find on their pages what they read there.
#[test]
fn every_implicit_parameter_of_the_admin_is_one_its_pages_may_hold() {
    let tera = load(&Replacements::default());
    for component in all().filter(|component| component.name.starts_with("admin.")) {
        let info = tera.get_component_definition(component.name).unwrap();
        for arg in info.args().iter().filter(|arg| arg.is_implicit()) {
            let held = implicit(arg.name())
                .unwrap_or_else(|| panic!("{}: `{}`", component.name, arg.name()));
            assert_eq!(arg.arg_type(), Some(held.arg_type), "{}", component.name);
        }
    }
}

#[test]
fn a_replacement_reads_what_every_page_holds() {
    assert_eq!(check(""), Ok(()));
    assert_eq!(check(", @csrf_token: string, @lang"), Ok(()));
}

#[test]
fn a_replacement_gives_a_default_to_what_only_some_pages_hold() {
    for (required, optional, name) in [
        (", @nav: map", ", @nav: map = {}", "`nav`"),
        (
            ", @admin_list_btn_edit: string",
            r#", @admin_list_btn_edit: string = """#,
            "`admin_list_btn_edit`",
        ),
        (", @nowhere", ", @nowhere = none", "`nowhere`"),
        // Without the `@`, nothing is read from the page.
        (", lang: string", r#", lang: string = """#, "`lang`"),
    ] {
        assert_eq!(
            check(required),
            Err(tf(error::COMPONENT_PARAM_NOT_PASSED, &[BADGE, name]))
        );
        assert_eq!(check(optional), Ok(()), "{optional}");
    }
}

#[test]
fn a_replacement_reads_the_page_under_its_type() {
    assert_eq!(
        check(", @csrf_token: map"),
        Err(tf(
            error::COMPONENT_PARAM_TYPE,
            &[BADGE, "csrf_token", "map", "string"]
        ))
    );
}
