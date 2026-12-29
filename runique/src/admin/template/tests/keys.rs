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
