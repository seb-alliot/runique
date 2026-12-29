use super::*;
use crate::component::{
    BlockEntry, ComponentKey,
    keys::{
        admin::{Block, Component as Key},
        form::Field,
    },
    own,
};

fn names(calls: &Calls, page: Page, model: Option<&str>) -> Vec<String> {
    calls
        .shown_on(page, model)
        .iter()
        .map(|shown| shown.name().to_string())
        .collect()
}

fn badge(html: &str) -> String {
    format!("{{% component admin.component.badge(...rest) %}}{html}{{% endcomponent %}}")
}

/// Every component of the admin is on a page or in a mail: none is left
/// that nothing shows.
#[test]
fn every_component_is_shown_somewhere() {
    let calls = Calls::of(&Replacements::default()).unwrap();
    let shown: HashSet<String> = Page::ALL
        .into_iter()
        .flat_map(|page| names(&calls, page, None))
        .collect();
    let mails = [Key::EmailReset.name(), Key::EmailWelcome.name()];
    let unused: Vec<&str> = calls
        .written()
        .iter()
        .map(|written| written.component.name)
        .filter(|name| name.starts_with("admin."))
        .filter(|name| !shown.contains(*name) && !mails.contains(name))
        .collect();
    assert!(unused.is_empty(), "{unused:?}");
}

#[test]
fn a_page_shows_its_layout_its_blocks_and_their_components() {
    let calls = Calls::of(&Replacements::default()).unwrap();
    let list = names(&calls, Page::List, None);
    for name in [
        Block::Navbar.name(),
        Block::ListTable.name(),
        Key::ListCard.name(),
        Key::Value.name(),
    ] {
        assert!(list.iter().any(|shown| shown == name), "{name}: {list:?}");
    }
    let login = names(&calls, Page::Login, None);
    assert!(!login.iter().any(|shown| shown == Block::Navbar.name()));
}

#[test]
fn a_model_shows_its_own_version_and_the_components_it_adds() {
    let mut model = Replacements::default();
    model.add(Key::Badge.component(), &badge("mine"));
    model.compose(
        BlockEntry::of(Block::ListPagination),
        vec![own(
            "shop.component.stock",
            "{% component shop.component.stock() %}{% endcomponent %}",
        )],
    );
    let mut components = Replacements::default();
    components.add_model("notes", model);
    let calls = Calls::of(&components).unwrap();

    let notes = names(&calls, Page::List, Some("notes"));
    assert!(notes.contains(&"admin.model.m0_notes.component.badge".to_string()));
    assert!(notes.contains(&"shop.component.stock".to_string()));
    let others = names(&calls, Page::List, Some("bare"));
    assert!(others.contains(&"admin.base.component.badge".to_string()));
    assert!(!others.contains(&"shop.component.stock".to_string()));
}

fn check(model: &str, key: impl ComponentKey, replaced: &[&str]) -> Result<(), String> {
    let mut own = Replacements::default();
    own.add(key.component(), key.component().content);
    let mut components = Replacements::default();
    components.add_model(model, own);
    Calls::of(&components)?.check_models(
        &components,
        &AdminSite::default(),
        &replaced.iter().copied().collect(),
    )
}

#[test]
fn a_model_only_changes_what_its_own_pages_show() {
    assert_eq!(check("notes", Block::ListTable, &[]), Ok(()));
    assert_eq!(check("users", Block::RightsGrid, &[]), Ok(()));
    assert_eq!(check("groupes", Block::Transfer, &[]), Ok(()));
    let refused = [
        check("notes", Block::DashboardResources, &[]),
        check("notes", Block::RightsGrid, &[]),
        check("users", Block::Transfer, &[]),
        check("notes", Key::EmailReset, &[]),
        check("notes", Field::Text, &[]),
    ];
    for refusal in refused {
        assert!(refusal.unwrap_err().contains('`'));
    }
}

#[test]
fn what_only_a_replaced_row_page_shows_is_refused() {
    assert_eq!(check("notes", Key::Badge, &["notes"]), Ok(()));
    assert_eq!(check("notes", Block::DetailFields, &["bare"]), Ok(()));
    let refusal = check("notes", Block::DetailFields, &["notes"]).unwrap_err();
    assert!(refusal.contains("Block::DetailFields"), "{refusal}");
}
