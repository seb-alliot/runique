use super::{FilterOption, Pager, clear_filter_query};
use crate::test_support::owned_pairs;

#[test]
fn a_value_turns_on_keeping_the_others() {
    let p = owned_pairs(&[("page", "4"), ("filter_lang", "fr"), ("search", "abc")]);
    let option = FilterOption::new(&p, "lang", "en".to_string());
    assert!(!option.active);
    assert_eq!(
        option.qs,
        "?filter_lang=fr&search=abc&filter_lang=en&page=1"
    );
}

#[test]
fn an_active_value_turns_off_alone() {
    let p = owned_pairs(&[
        ("filter_lang", "fr"),
        ("filter_lang", "en"),
        ("filter_x", "fr"),
    ]);
    let option = FilterOption::new(&p, "lang", "fr".to_string());
    assert!(option.active);
    assert_eq!(option.qs, "?filter_lang=en&filter_x=fr&page=1");
}

#[test]
fn a_filter_is_cleared_alone() {
    let p = owned_pairs(&[
        ("page", "2"),
        ("filter_lang", "fr"),
        ("filter_lang", "en"),
        ("filter_x", "a"),
    ]);
    assert_eq!(clear_filter_query(&p, "lang"), "?filter_x=a&page=1");
}

#[test]
fn an_option_encodes_its_value() {
    let option = FilterOption::new(&[], "lang", "a b&c".to_string());
    assert_eq!(option.qs, "?filter_lang=a%20b%26c&page=1");
}

#[test]
fn the_first_page_has_no_previous_and_its_next_keeps_the_query() {
    let p = owned_pairs(&[("sort_by", "title"), ("filter_status", "draft")]);
    let pager = Pager::new(&p, "page", "per_page", 1, Some(3), true, 25);
    assert_eq!(pager.previous_page_query, None);
    assert_eq!(
        pager.next_page_query.as_deref(),
        Some("?sort_by=title&filter_status=draft&page=2")
    );
}

#[test]
fn the_last_page_has_no_next() {
    let p = owned_pairs(&[("page", "3")]);
    let pager = Pager::new(&p, "page", "per_page", 3, Some(3), false, 25);
    assert_eq!(pager.next_page_query, None);
    assert_eq!(pager.previous_page_query.as_deref(), Some("?page=2"));
}

#[test]
fn a_page_past_the_last_steps_back_onto_the_last() {
    let p = owned_pairs(&[("page", "9")]);
    let pager = Pager::new(&p, "page", "per_page", 9, Some(3), false, 25);
    assert_eq!(pager.previous_page_query.as_deref(), Some("?page=3"));
}

#[test]
fn a_filter_group_moves_its_own_page_only() {
    let p = owned_pairs(&[("page", "2"), ("fpage_status", "3"), ("fpage_lang", "2")]);
    let pager = Pager::new(&p, "fpage_status", "fsize", 3, None, true, 10);
    assert_eq!(pager.page_count, None);
    assert_eq!(
        pager.previous_page_query.as_deref(),
        Some("?page=2&fpage_lang=2&fpage_status=2")
    );
    assert_eq!(
        pager.next_page_query.as_deref(),
        Some("?page=2&fpage_lang=2&fpage_status=4")
    );
}

#[test]
fn a_new_size_keeps_everything_but_the_page_and_the_size() {
    let p = owned_pairs(&[("page", "2"), ("per_page", "50"), ("search", "abc")]);
    let pager = Pager::new(&p, "page", "per_page", 2, Some(4), true, 50);
    assert_eq!(pager.keep, owned_pairs(&[("search", "abc")]));
    assert_eq!(pager.size_param, "per_page");
}

#[test]
fn names_and_values_are_url_encoded() {
    let p = owned_pairs(&[("search", "a b&c=d")]);
    let pager = Pager::new(&p, "page", "per_page", 1, Some(2), true, 25);
    assert_eq!(
        pager.next_page_query.as_deref(),
        Some("?search=a%20b%26c%3Dd&page=2")
    );
}

#[test]
fn a_size_outside_the_options_is_offered_too() {
    let pager = Pager::new(&[], "page", "per_page", 1, Some(1), false, 15);
    assert_eq!(pager.size_options, [10, 15, 25, 50, 100]);
}
