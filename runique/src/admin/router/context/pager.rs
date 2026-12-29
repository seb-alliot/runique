//! The pages of a list, and the query strings of their links.
use serde::Serialize;

use crate::admin::builder::list::PER_PAGE_OPTIONS;

/// Previous / next arrows and a page-size selector, the same for the list
/// and for each filter group (`admin.component.pager` and
/// `admin.component.page_size`). The links come built, every other parameter
/// of the page kept.
#[derive(Serialize, Clone)]
pub struct Pager {
    pub page: u64,
    /// Known for the list (from its total); `None` for a filter group, which
    /// only knows whether a next page exists.
    pub page_count: Option<u64>,
    /// `?…` of the previous page, `None` on the first.
    pub previous_page_query: Option<String>,
    /// `?…` of the next page, `None` on the last.
    pub next_page_query: Option<String>,
    /// Size now in force, and the sizes the selector offers.
    pub size: u64,
    pub size_options: Vec<u64>,
    /// The URL parameter the selector sends (`per_page`, `fsize`).
    pub size_param: String,
    /// The other parameters, sent as hidden inputs with a new size. The
    /// page is left out: a new size starts again from the first page.
    pub keep: Vec<(String, String)>,
}

impl Pager {
    /// The pager of `page` out of `params` (the page's whole query), moving
    /// with `page_param` and resized with `size_param`.
    pub(crate) fn new(
        params: &[(String, String)],
        page_param: &str,
        size_param: &str,
        page: u64,
        page_count: Option<u64>,
        has_next: bool,
        size: u64,
    ) -> Self {
        let at = |n: u64| query_string(params, page_param, &n.to_string());
        let mut size_options = PER_PAGE_OPTIONS.to_vec();
        if !size_options.contains(&size) {
            size_options.push(size);
            size_options.sort_unstable();
        }
        let prev = page_count.map_or(page.saturating_sub(1), |count| {
            page.saturating_sub(1).min(count)
        });
        Self {
            page,
            page_count,
            previous_page_query: (page > 1).then(|| at(prev.max(1))),
            next_page_query: has_next.then(|| at(page.saturating_add(1))),
            size,
            size_options,
            size_param: size_param.to_string(),
            keep: params
                .iter()
                .filter(|(k, _)| k != page_param && k != size_param)
                .cloned()
                .collect(),
        }
    }
}

/// `?k=v&…` of `params` with `key` set to `value`, every name and value
/// URL-encoded.
fn query_string(params: &[(String, String)], key: &str, value: &str) -> String {
    encoded_query(
        params
            .iter()
            .filter(|(k, _)| k != key)
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .chain(std::iter::once((key, value))),
    )
}

pub(super) fn encoded_query<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let pairs = pairs
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    format!("?{pairs}")
}

/// `?…` of the list with every value of `column` turned off.
pub(crate) fn clear_filter_query(params: &[(String, String)], column: &str) -> String {
    let name = format!("filter_{column}");
    encoded_query(
        params
            .iter()
            .filter(|(k, _)| k != "page" && *k != name)
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .chain(std::iter::once(("page", "1"))),
    )
}
