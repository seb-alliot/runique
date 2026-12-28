//! The values every page gets and no request changes, converted for Tera once.
use std::sync::{LazyLock, OnceLock};

use tera::{Context, Value};

use crate::{config::RuniqueConfig, http::og_image::resolve_og_image};

// Read once, on the first request: it never changes while the server runs,
// and `std::env::var` takes the process-wide environment lock on every call.
static ICON_IMAGE: LazyLock<String> = LazyLock::new(|| {
    std::env::var("ICON_IMAGE").unwrap_or("/runique/static/favicon_runique.ico".to_string())
});

/// Filled by the engine's first page from its configuration, which doesn't
/// change afterwards: `PageDefaults::default()` is all an engine written by
/// hand gives.
#[derive(Debug, Default)]
pub struct PageDefaults(OnceLock<Converted>);

#[derive(Debug)]
struct Converted {
    timezone: Value,
    static_runique: Value,
    icon_image: Value,
    og_image: Value,
}

impl PageDefaults {
    fn converted(&self, config: &RuniqueConfig) -> &Converted {
        self.0.get_or_init(|| {
            let public_url = config.server.listen.public_url.as_deref();
            Converted {
                timezone: Value::from_serializable(&config.timezone),
                static_runique: Value::from_serializable(&config.static_files),
                icon_image: Value::from(resolve_og_image(public_url, &ICON_IMAGE)),
                og_image: Value::from(resolve_og_image(public_url, &config.static_files.og_image)),
            }
        })
    }

    /// What every context starts from.
    pub(crate) fn give(&self, config: &RuniqueConfig, context: &mut Context) {
        let converted = self.converted(config);
        context.insert("debug", &config.debug);
        context.insert("dev", &config.dev);
        context.insert_value("timezone", converted.timezone.clone());
        context.insert_value("static_runique", converted.static_runique.clone());
    }

    /// The icon and the share image, for a page answering a real request.
    pub(crate) fn give_images(&self, config: &RuniqueConfig, context: &mut Context) {
        let converted = self.converted(config);
        context.insert_value("icon_image", converted.icon_image.clone());
        context.insert_value("og_image", converted.og_image.clone());
    }
}

#[cfg(test)]
mod tests {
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
            defaults.give(config, &mut context);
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
}
