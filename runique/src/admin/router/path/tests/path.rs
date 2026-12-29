use super::*;

#[test]
fn a_value_is_encoded_into_one_segment() {
    let paths = AdminPaths::new("/admin");
    assert_eq!(
        paths.edit_of("notes", "a/b?c"),
        "/admin/notes/a%2Fb%3Fc/edit"
    );
    assert_eq!(paths.list_of("notes"), "/admin/notes/list");
}

#[test]
fn an_accounts_groups_link_names_the_account_and_encodes_it() {
    let paths = AdminPaths::new("/admin");
    assert_eq!(paths.groups_of("users", "5"), "/admin/users/5/groups");
    assert_eq!(
        paths.groups_of("users", "a/b?c"),
        "/admin/users/a%2Fb%3Fc/groups"
    );
    assert_ne!(paths.groups_of("users", "5"), paths.rights_of("users", "5"));
}

#[test]
fn a_trailing_slash_of_the_prefix_is_dropped() {
    let paths = AdminPaths::new("/admin/");
    assert_eq!(paths.dashboard, "/admin/");
    assert_eq!(paths.dashboard_redirect, "/admin");
    assert_eq!(paths.history_entry_of(7), "/admin/history/7");
}

#[test]
fn the_history_carries_its_filters_encoded_or_none() {
    let paths = AdminPaths::new("/admin");
    assert_eq!(paths.history_with(&[]), "/admin/history");
    assert_eq!(
        paths.history_with(&[("resource", "notes"), ("object", "a&b")]),
        "/admin/history?resource=notes&object=a%26b"
    );
}

#[tokio::test]
async fn a_detail_by_language_is_written_in_the_one_shown() {
    use std::sync::Arc;

    use crate::{
        config::lang::SiteLangs,
        translation::{Lang, with_lang},
    };

    let paths = AdminPaths::new("/admin");
    let mut site = AdminSite::default();
    site.override_view(
        "notes".into(),
        AdminView::Detail,
        "/{lang}/notes/{id}".into(),
    );
    site.site_langs = Some(Arc::new(SiteLangs::new(
        Lang::Fr,
        vec![Lang::En],
        &[],
        None,
    )));
    // German isn't one of the site's: its own language instead.
    for (shown, path) in [
        (Lang::En, "/en/notes/3"),
        (Lang::Fr, "/fr/notes/3"),
        (Lang::De, "/fr/notes/3"),
    ] {
        let written = with_lang(shown, async { paths.detail_of(&site, "notes", "3") }).await;
        assert_eq!(written, path);
    }
}

#[test]
fn the_detail_follows_a_declared_override() {
    let paths = AdminPaths::new("/admin");
    let mut site = AdminSite::default();
    assert_eq!(
        paths.detail_of(&site, "notes", "3"),
        "/admin/notes/3/detail"
    );
    site.override_view("notes".into(), AdminView::Detail, "/my/notes/{id}".into());
    assert_eq!(paths.detail_of(&site, "notes", "3"), "/my/notes/3");
    assert_eq!(
        paths.detail_of(&site, "other", "3"),
        "/admin/other/3/detail"
    );
}
