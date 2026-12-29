use super::*;

/// A page reads the same values as when each was converted for it, and the
/// configuration is only read for the first one.
#[test]
fn a_page_gets_the_configurations_values_converted_once() {
    let mut config = RuniqueConfig {
        timezone: "Europe/Paris".to_string(),
        ..RuniqueConfig::default()
    };
    config.server.listen.public_url = Some("https://site.test".to_string());
    config.static_files.og_image = "share.png".to_string();
    let defaults = PageDefaults::default();
    let given = |config: &RuniqueConfig| {
        let mut context = Context::new();
        defaults.insert_defaults(config, &mut context);
        defaults.give_images(config, &mut context);
        context
    };

    let mut expected = Context::new();
    expected.insert("debug", &config.debug);
    expected.insert("dev", &config.dev);
    expected.insert("timezone", "Europe/Paris");
    expected.insert("static_runique", &config.static_files);
    expected.insert(
        "icon_image",
        &resolve_og_image(Some("https://site.test"), &ICON_IMAGE),
    );
    expected.insert("og_image", "https://site.test/share.png");
    assert_eq!(given(&config), expected);

    config.timezone = "UTC".to_string();
    assert_eq!(given(&config), expected, "converted once");
}
