//! `.with_component(…)`: the only way a project replaces a component of
//! Runique, seen on the application it builds.
use runique::{
    app::RuniqueApp,
    component::{self, keys::form::Field},
    config::RuniqueConfig,
    errors::types::build_error::BuildFailure,
    forms::{fields::TextField, traits::form_field::FormField},
};
use serial_test::serial;

use crate::helpers::{db::fresh_db, temp::TempDir};

const MINE: &str = "{% component form.component.text(field: map, ...rest) %}\
                    <mine {{ field.name }}>\
                    {% endcomponent form.component.text %}";

fn dev_config() -> RuniqueConfig {
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    config.server.tls.certificate.automatic = false;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();
    config
}

/// Builds the application with `contents` as replacements, on `config`.
async fn build(config: RuniqueConfig, contents: &[(Field, &str)]) -> Result<RuniqueApp, String> {
    let mut builder = RuniqueApp::builder(config)
        .with_database(fresh_db().await)
        .static_files(|s| s.enabled(false));
    for (key, content) in contents {
        builder = builder.with_component(*key, content);
    }
    builder.build().await.map_err(|e| match e.failure {
        BuildFailure::TemplateLoadFailed(message) => message,
        other => panic!("not a template failure: {other:?}"),
    })
}

/// The message of a build that must be refused.
async fn refusal(config: RuniqueConfig, contents: &[(Field, &str)]) -> String {
    match build(config, contents).await {
        Ok(_) => panic!("the build must be refused"),
        Err(message) => message,
    }
}

#[tokio::test]
#[serial]
async fn the_component_given_to_the_builder_renders_the_fields() {
    let app = build(dev_config(), &[(component::keys::form::Field::Text, MINE)])
        .await
        .expect("app builds");
    let html = TextField::text("title").render(&app.engine.tera).unwrap();
    assert_eq!(html, "<mine title>");
}

#[tokio::test]
#[serial]
async fn a_component_given_twice_refuses_the_start() {
    let message = refusal(dev_config(), &[(Field::Text, MINE), (Field::Text, MINE)]).await;
    assert!(
        message.contains("component::keys::form::Field::Text"),
        "{message}"
    );
}

#[tokio::test]
#[serial]
async fn a_component_that_cannot_take_what_runique_passes_refuses_the_start() {
    let source = "{% component form.component.text(field: map) %}{% endcomponent %}";
    let message = refusal(dev_config(), &[(Field::Text, source)]).await;
    assert!(message.contains("`input_type`"), "{message}");
}

#[tokio::test]
#[serial]
async fn a_file_with_the_old_name_of_a_component_refuses_the_start() {
    let templates = TempDir::new("rq_old_component");
    std::fs::write(templates.join("base_string.html"), "<input>").unwrap();
    let mut config = dev_config();
    config.static_files.templates_dir = vec![templates.path().to_string_lossy().into_owned()];
    let message = refusal(config, &[]).await;
    assert!(
        message.contains("base_string.html")
            && message.contains(".with_component(component::keys::form::Field::Text"),
        "{message}"
    );
}

#[tokio::test]
#[serial]
async fn a_component_that_reads_what_it_does_not_declare_refuses_the_start() {
    let source = "{% component form.component.errors(errors) %}{{ zebra }}{% endcomponent %}";
    let message = refusal(dev_config(), &[(Field::Errors, source)]).await;
    assert!(
        message.contains("component::keys::form::Field::Errors") && message.contains("`zebra`"),
        "{message}"
    );
}

#[tokio::test]
#[serial]
async fn a_component_of_a_form_that_writes_the_csrf_token_refuses_the_start() {
    let source = "{% component form.component.errors(errors) %}{% csrf %}{% endcomponent %}";
    let message = refusal(dev_config(), &[(Field::Errors, source)]).await;
    assert!(
        message.contains("`{% csrf %}`") && !message.contains("@csrf_token"),
        "{message}"
    );
}

#[cfg(feature = "admin")]
#[tokio::test]
#[serial]
async fn a_component_of_the_admin_that_writes_the_token_undeclared_refuses_the_start() {
    let source = "{% component admin.component.badge(...rest) %}{% csrf %}{% endcomponent %}";
    let result = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .static_files(|s| s.enabled(false))
        .with_component(component::keys::admin::Component::Badge, source)
        .build()
        .await;
    let message = result.err().expect("refused").to_string();
    assert!(message.contains("`@csrf_token: string`"), "{message}");
}

#[cfg(feature = "admin")]
#[tokio::test]
#[serial]
async fn a_component_of_the_admin_is_replaced_by_its_key() {
    let mine = "{% component admin.component.badge(label: string, @lang: string, ...rest) %}\
                <mark lang=\"{{ lang }}\">{{ label }}</mark>\
                {% endcomponent admin.component.badge %}";
    let app = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .static_files(|s| s.enabled(false))
        .with_component(component::keys::admin::Component::Badge, mine)
        .build()
        .await
        .expect("app builds");
    let (mut args, mut page) = (runique::tera::Context::new(), runique::tera::Context::new());
    args.insert("label", "a");
    page.insert("lang", "fr");
    let html = app
        .engine
        .tera
        .render_component_with_implicits("admin.component.badge", &args, &page, None, true)
        .unwrap();
    assert_eq!(html, r#"<mark lang="fr">a</mark>"#);
}
