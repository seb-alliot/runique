//! Helpers for calling Tera 2 filters/functions directly from unit tests.
//!
//! Tera 2 hands filters and functions a `Kwargs` and a `&State` instead of a plain
//! `HashMap`. Both are cheap to build but verbose, so the scaffolding lives here
//! rather than being copy-pasted into every test.
//!
//! ```rust
//! let ctx = Context::new();
//! let state = State::new(&ctx);            // must be a local: State borrows it
//! let args = kwargs([("link", Value::from("index"))]);
//! let url = LinkFunction::new(url_registry).call(args, &state).unwrap();
//! ```

use std::sync::Arc;

use tera::{
    Kwargs, Value,
    value::{Key, Map},
};

/// `body` as the component `name`, the way Runique's own fields are rendered:
/// it takes `params` and lets the other arguments by.
pub fn component(name: &str, params: &str, body: &str) -> String {
    let params = if params.is_empty() {
        String::new()
    } else {
        format!("{params}, ")
    };
    format!("{{% component {name}({params}...rest) %}}{body}{{% endcomponent {name} %}}")
}

/// Builds a `Kwargs` from `(name, value)` pairs.
pub fn kwargs<const N: usize>(pairs: [(&'static str, Value); N]) -> Kwargs {
    let mut map = Map::new();
    for (key, value) in pairs {
        map.insert(Key::from(key), value);
    }
    Kwargs::new(Arc::new(map))
}

/// Builds an empty `Kwargs`, for filters and functions called without arguments.
pub fn no_kwargs() -> Kwargs {
    Kwargs::new(Arc::new(Map::new()))
}

/// The URLs of the static files and the media: the project's, then Runique's.
pub fn urls(
    static_url: &str,
    media_url: &str,
    runique_static: &str,
    runique_media: &str,
) -> runique::config::StaticConfig {
    runique::config::StaticConfig {
        static_url: static_url.to_string(),
        media_url: media_url.to_string(),
        static_runique_url: runique_static.to_string(),
        media_runique: runique_media.to_string(),
        ..Default::default()
    }
}
