use runique_i18n::keys::framework::build::error;
use tera::Tera;

use crate::component::{
    ComponentKey, Replacements,
    keys::form::Field,
    parse::source::{definitions, tags},
};
use crate::{config::RuniqueConfig, templates::loader::TemplateLoader, translation::tf};

const KEY: &str = "component::keys::form::Field::Errors";

/// What the application loads with `project`, and the `files` of its folder.
fn load(project: &Replacements, files: &[(&str, &str)]) -> Tera {
    let dir = std::env::temp_dir().join(format!("rq_body_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, content) in files {
        std::fs::write(dir.join(name), content).unwrap();
    }
    let mut config = RuniqueConfig {
        dev: true,
        components: project.clone(),
        ..Default::default()
    };
    config.static_files.templates_dir = vec![dir.to_string_lossy().into_owned()];
    let tera = TemplateLoader::init(&config, Default::default());
    let _ = std::fs::remove_dir_all(&dir);
    tera.unwrap()
}

/// The startup's check on `content`, given for `form.component.errors`.
fn check_with(content: &str, files: &[(&str, &str)]) -> Result<(), String> {
    let mut project = Replacements::default();
    project.add(Field::Errors.component(), content);
    project.check_bodies(&load(&project, files))
}

/// The same on a component with these parameters and this body.
fn check(params: &str, body: &str) -> Result<(), String> {
    check_with(&errors(params, body), &[])
}

fn errors(params: &str, body: &str) -> String {
    format!("{{% component form.component.errors({params}) %}}{body}{{% endcomponent %}}")
}

fn not_declared(names: &str) -> Result<(), String> {
    Err(tf(error::COMPONENT_VARIABLE_NOT_DECLARED, &[KEY, names]))
}

#[test]
fn every_component_of_runique_declares_what_it_reads() {
    let project = Replacements::default();
    assert_eq!(project.check_bodies(&load(&project, &[])), Ok(()));
}

#[test]
fn a_variable_nobody_declares_is_refused() {
    assert_eq!(check("errors", "{{ zebra }}"), not_declared("`zebra`"));
    assert_eq!(
        check(
            "errors",
            "{% if zebra %}{{ errors }}{{ apple.id }}{% endif %}"
        ),
        not_declared("`apple`, `zebra`")
    );
}

#[test]
fn a_typo_names_the_parameter_meant() {
    assert_eq!(
        check("errors", "{{ erors }}"),
        Err(tf(
            error::COMPONENT_VARIABLE_NOT_DECLARED_HINT,
            &[KEY, "erors", "errors"]
        ))
    );
}

#[test]
fn what_a_component_declares_or_creates_is_accepted() {
    let body = r#"{% set first = errors %}{{ first }}{{ rows }}{{ page }}{{ body }}
        {% for key, value in rest %}{{ loop.index }}{{ key }}{{ value }}{% endfor %}
        {# {{ hidden }} {% endcomponent %} #}
        {% raw %}{{ hidden }}{% endcomponent %}{% endraw %}
        {{ "{% endcomponent %}" }}"#;
    assert_eq!(
        check("errors, rows = 3, @page = none, ...rest", body),
        Ok(())
    );
}

#[test]
fn the_variable_of_a_loop_ends_with_it() {
    assert_eq!(
        check("errors", "{% for e in errors %}{{ e }}{% endfor %}{{ e }}"),
        not_declared("`e`")
    );
}

/// An included template sees the parameters and the locals of the component,
/// and nothing of the page.
#[test]
fn an_included_template_reads_what_the_component_has() {
    let files = [("row.html", "{{ item }}{{ shared }}")];
    let body = r#"{% for item in errors %}{% include "row.html" %}{% endfor %}"#;
    assert_eq!(
        check_with(&errors("errors", body), &files),
        not_declared("`shared`")
    );
    assert_eq!(
        check_with(&errors("errors, shared = 1", body), &files),
        Ok(())
    );
}

#[test]
fn every_component_of_a_content_is_checked() {
    let helper = "{% component mine.helper() %}{{ zebra }}{% endcomponent %}";
    let content = format!("{}{helper}", errors("errors", ""));
    assert_eq!(check_with(&content, &[]), not_declared("`zebra`"));
}

/// A form adds its token itself: a component it renders has nothing to write.
#[test]
fn a_component_of_a_form_writes_no_token() {
    let refused = Err(tf(error::COMPONENT_CSRF_IN_FORM, &[KEY]));
    for params in [
        "errors",
        "errors, ...rest",
        r#"errors, csrf_token = """#,
        r#"errors, @csrf_token = """#,
    ] {
        assert_eq!(check(params, "{% csrf %}"), refused, "{params}");
    }
    let files = [("part.html", "{% csrf %}")];
    let included = errors("errors", r#"{% include "part.html" %}"#);
    assert_eq!(check_with(&included, &files), refused);
}

/// Undeclared, or with a default, the token could be empty without an error.
#[cfg(feature = "admin")]
#[test]
fn a_component_of_the_admin_declares_the_token_it_writes() {
    use crate::component::keys::admin::Component;

    let check = |params: &str| {
        let content = format!(
            "{{% component admin.component.badge({params}) %}}{{% csrf %}}{{% endcomponent %}}"
        );
        let mut project = Replacements::default();
        project.add(Component::Badge.component(), &content);
        project.check_bodies(&load(&project, &[]))
    };
    let refused = Err(tf(
        error::COMPONENT_CSRF_NOT_DECLARED,
        &["component::keys::admin::Component::Badge"],
    ));
    for params in ["...rest", r#"@csrf_token = "", ...rest"#] {
        assert_eq!(check(params), refused, "{params}");
    }
    assert_eq!(check("@csrf_token: string, ...rest"), Ok(()));
}

// ── Reading a source ────────────────────────────────────────────────────────

#[test]
fn a_definition_is_cut_where_tera_cuts_it() {
    let source = r#"{# {% component no.no() %} #}
{%- component a.b(x = "%}", y = '{% endcomponent %}') {"loop": "z"} -%}
{% if x %}{{ "{% endcomponent %}" }}{% endif %}{%- endcomponent a.b %}
{% component c() %}C{% endcomponent %}"#;
    let found = definitions(source);
    let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["a.b", "c"]);
    assert_eq!(
        found[0].head,
        r#"{%- component a.b(x = "%}", y = '{% endcomponent %}') {"loop": "z"} -%}"#
    );
    assert_eq!(
        found[0].body,
        "\n{% if x %}{{ \"{% endcomponent %}\" }}{% endif %}"
    );
    assert_eq!(found[1].body, "C");
}

#[test]
fn a_tag_is_known_by_its_whole_first_word() {
    let words: Vec<&str> = tags("{% components %}{% component x() %}{% <x.y> %}")
        .map(|tag| tag.word)
        .collect();
    assert_eq!(words, ["components", "component", ""]);
}
