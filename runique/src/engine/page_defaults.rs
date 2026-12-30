//! The values every page gets and no request changes, converted for Tera once.
use std::sync::{LazyLock, OnceLock};

use serde::Serialize;
use tera::{Context, Value};

use crate::{
    config::RuniqueConfig, config::server::listen::public_url::resolve_og_image,
    macros::context::insert_fields,
};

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

/// What every context starts from.
#[derive(Serialize)]
struct Defaults<'a> {
    debug: bool,
    dev: bool,
    timezone: &'a Value,
    static_runique: &'a Value,
}

#[derive(Serialize)]
struct Images<'a> {
    icon_image: &'a Value,
    og_image: &'a Value,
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
    pub(crate) fn insert_defaults(&self, config: &RuniqueConfig, context: &mut Context) {
        let converted = self.converted(config);
        insert_fields(
            context,
            &Defaults {
                debug: config.debug,
                dev: config.dev,
                timezone: &converted.timezone,
                static_runique: &converted.static_runique,
            },
        );
    }

    /// The icon and the share image, for a page answering a real request.
    pub(crate) fn give_images(&self, config: &RuniqueConfig, context: &mut Context) {
        let converted = self.converted(config);
        insert_fields(
            context,
            &Images {
                icon_image: &converted.icon_image,
                og_image: &converted.og_image,
            },
        );
    }
}

#[cfg(test)]
#[path = "tests/page_defaults.rs"]
mod tests;
