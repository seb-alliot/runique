//! What the pages of the admin hold, by name: the variables a component may
//! read from the page showing it (`@name`), with their type.
use tera::ComponentArgType::{self, Array, Bool, Integer, Map, String as Text};

use super::Page;
use crate::admin::constants::ADMIN_MESSAGE_KEYS;

/// `None`: any type, or sometimes `none`.
type Key = (&'static str, Option<ComponentArgType>);

/// On every page, put there by the request.
const REQUEST: &[Key] = &[
    ("debug", Some(Bool)),
    ("dev", Some(Bool)),
    ("lang", Some(Text)),
    ("csrf_token", Some(Text)),
    ("timezone", Some(Text)),
    ("csp_nonce", Some(Text)),
    ("static_runique", Some(Map)),
    ("messages", Some(Array)),
    ("icon_image", Some(Text)),
    ("og_image", Some(Text)),
    ("current_path", Some(Text)),
    ("stylesheets", Some(Array)),
    ("admin_prefix", Some(Text)),
    ("site_title", Some(Text)),
];

/// On every page but the login: the menu and the top bar.
const LAYOUT: &[Key] = &[
    ("current_user", Some(Map)),
    ("nav", Some(Map)),
    ("resources", Some(Array)),
    ("crumbs", Some(Array)),
    ("current_resource", Some(Text)),
    ("current_page", Some(Text)),
];

/// The keys of each page itself, without its texts (`admin_<section>_<key>`).
/// Kept exact by `each_page_holds_its_keys`, from the structures its handler
/// fills.
pub(crate) const PAGE_KEYS: &[(Page, &[Key])] = &[
    (Page::Login, &[("login", Some(Map))]),
    (
        Page::Dashboard,
        &[("cards", Some(Array)), ("my_groups", Some(Array))],
    ),
    (
        Page::List,
        &[
            ("resource", Some(Map)),
            ("resource_links", Some(Map)),
            ("has_entries", Some(Bool)),
            ("table_empty", Some(Bool)),
            ("list_search", Some(Map)),
            ("filters", Some(Map)),
            ("bulk", Some(Map)),
            ("columns", Some(Array)),
            ("sorts", Some(Array)),
            ("entries", Some(Array)),
            ("return_qs", Some(Text)),
            ("total", Some(Integer)),
            ("list_pager", Some(Map)),
        ],
    ),
    (
        Page::Create,
        &[
            ("resource", Some(Map)),
            ("resource_key", Some(Text)),
            ("list_url", Some(Text)),
            ("form_fields", None),
            ("form_action", Some(Text)),
            ("cancel_url", Some(Text)),
            ("cancel_label", Some(Text)),
            ("submit_label", Some(Text)),
            ("no_fields_label", Some(Text)),
        ],
    ),
    (
        Page::Edit,
        &[
            ("resource", Some(Map)),
            ("resource_key", Some(Text)),
            ("list_url", Some(Text)),
            ("object_id", Some(Text)),
            ("form_fields", None),
            ("form_action", Some(Text)),
            ("cancel_url", Some(Text)),
            ("cancel_label", Some(Text)),
            ("submit_label", Some(Text)),
            ("no_fields_label", Some(Text)),
        ],
    ),
    (
        Page::Detail,
        &[
            ("resource", Some(Map)),
            ("resource_key", Some(Text)),
            ("object_id", Some(Text)),
            ("actions", Some(Map)),
            ("sheet", Some(Map)),
            ("memberships", None),
            ("transfer", None),
            ("delete_url", None),
        ],
    ),
    (
        Page::History,
        &[
            ("history_url", Some(Text)),
            ("entries", Some(Array)),
            ("filters", Some(Map)),
            ("pager", Some(Map)),
        ],
    ),
    (
        Page::HistoryDiff,
        &[
            ("history_url", Some(Text)),
            ("entry", Some(Map)),
            ("changes", Some(Array)),
        ],
    ),
    (
        Page::Rights,
        &[
            ("resource", Some(Map)),
            ("resource_key", Some(Text)),
            ("list_url", Some(Text)),
            ("form_action", Some(Text)),
            ("object_id", Some(Text)),
            ("account_name", Some(Text)),
            ("tables", Some(Array)),
            ("is_group", Some(Bool)),
            ("group_select", None),
            ("form_fields", None),
            ("cancel_url", Some(Text)),
        ],
    ),
    (
        Page::Transfer,
        &[
            ("resource", Some(Map)),
            ("list_url", Some(Text)),
            ("detail_url", Some(Text)),
            ("form_action", Some(Text)),
            ("group", Some(Text)),
            ("from", Some(Text)),
            ("to", Some(Text)),
            ("to_id", Some(Text)),
            ("lines", Some(Array)),
            ("shown", Some(Text)),
        ],
    ),
];

/// Every key `page` holds.
pub(crate) fn of(page: Page) -> impl Iterator<Item = Key> {
    let own = PAGE_KEYS
        .iter()
        .filter(move |(of, _)| *of == page)
        .flat_map(|(_, keys)| keys.iter());
    let layout: &'static [Key] = if page == Page::Login { &[] } else { LAYOUT };
    let texts = ADMIN_MESSAGE_KEYS.iter().filter(move |(_, key)| {
        page.message_sections()
            .iter()
            .any(|section| key.starts_with(&format!("admin.{section}.")))
    });
    REQUEST
        .iter()
        .chain(layout)
        .chain(own)
        .copied()
        .chain(texts.map(|(variable, _)| (*variable, Some(Text))))
}

/// The type of `name` on the pages holding it, `None` inside when it differs
/// from one to the other; `None` when no page holds it.
pub(crate) fn held(name: &str) -> Option<Option<ComponentArgType>> {
    Page::ALL
        .into_iter()
        .flat_map(of)
        .filter(|(key, _)| *key == name)
        .map(|(_, arg_type)| arg_type)
        .reduce(|one, other| if one == other { one } else { None })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_has_its_type_and_an_unknown_one_none() {
        assert_eq!(held("csrf_token"), Some(Some(Text)));
        assert_eq!(held("nav"), Some(Some(Map)));
        assert_eq!(held("admin_base_dashboard"), Some(Some(Text)));
        assert_eq!(held("memberships"), Some(None), "may be none");
        assert_eq!(held("guild"), None);
    }

    #[test]
    fn a_page_holds_its_own_keys_and_texts_only() {
        let holds = |page: Page, name: &str| of(page).any(|(key, _)| key == name);
        assert!(holds(Page::List, "columns") && !holds(Page::Edit, "columns"));
        assert!(holds(Page::Login, "login") && !holds(Page::Login, "nav"));
        assert!(holds(Page::Detail, "admin_list_bool_true"));
        assert!(!holds(Page::History, "admin_list_bool_true"));
    }
}
