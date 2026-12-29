use std::{fs, sync::Arc};

use tera::Context;

use super::DevTemplates;
use crate::{config::RuniqueConfig, test_support::test_dir};

fn page(templates: &DevTemplates, config: &RuniqueConfig, name: &str) -> Option<String> {
    let tera = templates.current(config, Default::default()).ok()?;
    tera.render(name, &Context::new()).ok()
}

#[test]
fn templates_are_loaded_again_only_when_a_file_changed() {
    let dir = test_dir("dev-templates");
    let mut config = RuniqueConfig {
        dev: true,
        ..Default::default()
    };
    config.static_files.templates_dir = vec![dir.to_string_lossy().into_owned()];
    let templates = DevTemplates::default();

    fs::write(dir.join("page.html"), "first").unwrap();
    assert_eq!(
        page(&templates, &config, "page.html").as_deref(),
        Some("first")
    );
    let before = templates.current(&config, Default::default()).unwrap();
    let after = templates.current(&config, Default::default()).unwrap();
    assert!(Arc::ptr_eq(&before, &after), "nothing changed: kept");

    fs::write(dir.join("page.html"), "second text").unwrap();
    assert_eq!(
        page(&templates, &config, "page.html").as_deref(),
        Some("second text"),
        "edited"
    );

    fs::write(dir.join("other.html"), "added").unwrap();
    assert_eq!(
        page(&templates, &config, "other.html").as_deref(),
        Some("added")
    );

    fs::remove_file(dir.join("other.html")).unwrap();
    assert_eq!(page(&templates, &config, "other.html"), None, "removed");

    fs::write(dir.join("page.html"), "{% if %}").unwrap();
    assert!(templates.current(&config, Default::default()).is_err());
    fs::write(dir.join("page.html"), "fixed").unwrap();
    assert_eq!(
        page(&templates, &config, "page.html").as_deref(),
        Some("fixed")
    );

    let _ = fs::remove_dir_all(&dir);
}
