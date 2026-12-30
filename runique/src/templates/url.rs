//! Tera `link` function: named URL resolution from the global registry, with optional parameters.
use std::sync::Arc;

use serde_json::Value;
use tera::{Error, Function, Kwargs, State, TeraResult};

use crate::{
    aliases::{ARlockmap, JsonMap},
    config::lang::{SiteLangs, lang_position},
    router::register_url::resolve,
};

/// Tera `{% link %}` function: resolves a named route to its URL, substituting
/// `{param}` placeholders from the given kwargs and appending a `?query` string
/// built from a `query` kwarg (raw string or object).
///
/// On a site of several languages, a `{lang}` left out of the tag is the
/// language being answered.
pub struct LinkFunction {
    url_registry: ARlockmap,
    site: Option<Arc<SiteLangs>>,
}

impl LinkFunction {
    /// The links of the routes in `url_registry`.
    pub fn new(url_registry: ARlockmap) -> Self {
        Self {
            url_registry,
            site: None,
        }
    }

    /// The same, for a site of several languages when `site` names them.
    pub(crate) fn for_site(self, site: Option<Arc<SiteLangs>>) -> Self {
        Self { site, ..self }
    }
}

impl Function<TeraResult<String>> for LinkFunction {
    fn call(&self, kwargs: Kwargs, _: &State) -> TeraResult<String> {
        link_function(&kwargs, &self.url_registry, self.site.as_deref())
    }
}

/// Whether the route named `name` is written with `{lang}`.
fn takes_lang(url_registry: &ARlockmap, name: &str) -> bool {
    url_registry
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(name)
        .is_some_and(|route| lang_position(route).is_some())
}

fn link_function(
    kwargs: &Kwargs,
    url_registry: &ARlockmap,
    site: Option<&SiteLangs>,
) -> TeraResult<String> {
    // A missing or non-string `link` is reported by Tera itself.
    let link_name = kwargs.must_get::<&str>("link")?;

    // The remaining arguments are route/query parameters of arbitrary shape
    // (`query` may itself be an object). Deserializing into `serde_json::Value`
    // keeps the pattern-matching below on a public enum — `tera::Value` has
    // private fields and no variants to match on.
    let args: JsonMap = kwargs.deserialize()?;

    // Route parameters {id}, {slug}, etc.: encoded and checked by `resolve`.
    let params: Vec<(&str, String)> = args
        .iter()
        .filter(|(k, _)| *k != "link" && *k != "query")
        .map(|(k, v)| {
            let value = match v {
                Value::String(s) => s.clone(),
                _ => v.to_string(),
            };
            (k.as_str(), value)
        })
        .collect();
    let mut params: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
    if let Some(site) = site
        && !args.contains_key("lang")
        && takes_lang(url_registry, link_name)
    {
        params.push(("lang", site.address_lang().code()));
    }
    let mut result =
        resolve(url_registry, link_name, &params).map_err(|e| Error::message(e.to_string()))?;

    // Handle query string parameters
    if let Some(query_val) = args.get("query") {
        let query_str = match query_val {
            Value::String(s) => s.clone(),
            Value::Object(map) => {
                // Build ?k1=v1&k2=v2
                map.iter()
                    .map(|(k, v)| {
                        let v_encoded: String = match v {
                            Value::String(s) => urlencoding::encode(s).into_owned(),
                            Value::Number(n) => n.to_string(),
                            _ => urlencoding::encode(&v.to_string()).into_owned(),
                        };
                        format!("{}={}", k, v_encoded)
                    })
                    .collect::<Vec<_>>()
                    .join("&")
            }
            _ => query_val.to_string(),
        };

        if !query_str.is_empty() {
            result.push('?');
            result.push_str(&query_str);
        }
    }

    Ok(result)
}

// Usage examples in templates:
//
// Simple route:
//   {% link "index" %}
//   → /
//
// Route parameter:
//   {% link "article_detail" id=article.id %}
//   → /articles/42
//
// `{lang}` route of a site of several languages, answering in French:
//   {% link "pricing" %}            → /fr/pricing
//   {% link "pricing" lang="en" %}  → /en/pricing
//
// Without query:
//   {% link "article_list" %}
//   → /articles
//
// With query (object):
//   {% link "article_list" query={"page": 2, "search": "rust"} %}
//   → /articles?page=2&search=rust
//
// With query (raw string):
//   {% link "article_list" query="page=2&search=rust" %}
//   → /articles?page=2&search=rust
