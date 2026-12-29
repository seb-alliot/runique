use runique_i18n::keys::framework::build::error;
use serde_json::{Value, json};
use tera::{Context, Tera};

use crate::component::{
    BlockEntry, ComponentKey, Replacements, all,
    keys::admin::{self, implicit},
    own,
};
use crate::{
    admin::constants::ADMIN_MESSAGE_KEYS, config::RuniqueConfig, templates::loader::TemplateLoader,
    translation::tf,
};

const BADGE: &str = "component::keys::admin::Component::Badge";

fn load(project: &Replacements) -> Tera {
    let config = RuniqueConfig {
        dev: true,
        components: project.clone(),
        ..Default::default()
    };
    TemplateLoader::init(&config, Default::default()).unwrap()
}

/// The startup's checks on a badge with these parameters after its own.
fn check(params: &str) -> Result<(), String> {
    let content = format!(
        "{{% component admin.component.badge(label: string, kind = \"\", class = \"\"{params}) %}}{{{{ label }}}}{{% endcomponent %}}"
    );
    let mut project = Replacements::default();
    project.add(admin::Component::Badge.component(), &content);
    project.check_contents()?;
    let loaded = load(&project);
    project.check_signatures(&load(&Replacements::default()), &loaded)?;
    project.check_bodies(&loaded)
}

#[test]
fn a_badge_keeps_its_html() {
    let tera = load(&Replacements::default());
    let html = |args: &[(&'static str, &str)]| {
        let mut context = Context::new();
        for (name, value) in args {
            context.insert(*name, value);
        }
        tera.render_component("admin.component.badge", &context, None, true)
            .unwrap()
    };
    assert_eq!(
        html(&[("label", "<b>")]),
        r#"<span class="admin-badge admin-badge--neutral">&lt;b&gt;</span>"#
    );
    assert_eq!(
        html(&[
            ("label", "a"),
            ("kind", "green"),
            ("class", "admin-list__flag")
        ]),
        r#"<span class="admin-badge admin-list__flag admin-badge--green">a</span>"#
    );
}

/// Runique's own admin components find on their pages what they read there.
#[test]
fn every_implicit_parameter_of_the_admin_is_one_its_pages_may_hold() {
    let tera = load(&Replacements::default());
    for component in all().filter(|component| component.name.starts_with("admin.")) {
        let info = tera.get_component_definition(component.name).unwrap();
        for arg in info.args().iter().filter(|arg| arg.is_implicit()) {
            let held = implicit(arg.name())
                .unwrap_or_else(|| panic!("{}: `{}`", component.name, arg.name()));
            if arg.arg_type().is_some() {
                assert_eq!(arg.arg_type(), held.arg_type, "{}", component.name);
            }
        }
    }
}

#[test]
fn a_replacement_reads_what_a_page_holds() {
    assert_eq!(check(""), Ok(()));
    for params in [
        ", @csrf_token: string, @lang",
        ", @nav: map",
        ", @admin_list_btn_edit: string",
        ", @memberships",
    ] {
        assert_eq!(check(params), Ok(()), "{params}");
    }
}

#[test]
fn a_replacement_gives_a_default_to_what_no_page_holds() {
    for (required, optional, name) in [
        (", @nowhere", ", @nowhere = none", "`nowhere`"),
        // Without the `@`, nothing is read from the page.
        (", lang: string", r#", lang: string = """#, "`lang`"),
    ] {
        assert_eq!(
            check(required),
            Err(tf(error::COMPONENT_PARAM_NOT_PASSED, &[BADGE, name]))
        );
        assert_eq!(check(optional), Ok(()), "{optional}");
    }
}

#[test]
fn a_replacement_reads_the_page_under_its_type() {
    assert_eq!(
        check(", @csrf_token: map"),
        Err(tf(
            error::COMPONENT_PARAM_TYPE,
            &[BADGE, "csrf_token", "map", "string"]
        ))
    );
    // Sometimes `none`, that Tera refuses for a type.
    assert_eq!(
        check(", @memberships: map"),
        Err(tf(
            error::COMPONENT_PARAM_TYPE,
            &[BADGE, "memberships", "map", "any"]
        ))
    );
}

// ── Runique's own components: the HTML they had in the templates ────────────

/// `name` rendered by `tera` on a page whose translated texts are their own
/// names, the spaces between its tags left out.
fn render(tera: &Tera, name: &str, args: &Value, body: Option<&str>) -> String {
    let mut page = Context::new();
    page.insert("csrf_token", "tok");
    for (text, _) in ADMIN_MESSAGE_KEYS {
        page.insert(*text, text);
    }
    let args = Context::from_serialize(args).unwrap();
    tera.render_component_with_implicits(name, &args, &page, body, true)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("> <", "><")
}

fn html(name: &str, args: Value) -> String {
    render(&load(&Replacements::default()), name, &args, None)
}

fn html_with_body(name: &str, args: Value, body: &str) -> String {
    render(&load(&Replacements::default()), name, &args, Some(body))
}

#[test]
fn an_icon_has_a_size_or_leaves_it_to_the_stylesheet() {
    assert_eq!(
        html("admin.component.icon", json!({"name": "eye", "size": 14})),
        r##"<svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true"><use href="#pi-eye"/></svg>"##
    );
    assert_eq!(
        html("admin.component.icon", json!({"name": "eye", "class": "k"})),
        r##"<svg class="k" viewBox="0 0 24 24" aria-hidden="true"><use href="#pi-eye"/></svg>"##
    );
}

/// Every drawing a component of Runique names is in the sprite.
#[test]
fn every_icon_named_by_a_component_is_drawn() {
    let sprite = html("admin.internal.icons", json!({}));
    let mut named = 0;
    for component in all().filter(|component| component.name.starts_with("admin.")) {
        let calls = component.content.split("admin.component.icon name=\"");
        let items = component.content.split(" icon=\"");
        for name in calls.skip(1).chain(items.skip(1)) {
            let name = name.split('"').next().unwrap();
            assert!(
                sprite.contains(&format!(r#"id="pi-{name}""#)),
                "{}: {name}",
                component.name
            );
            named += 1;
        }
    }
    assert!(named > 0);
}

#[test]
fn a_value_is_shown_by_its_kind() {
    let value = |value: Value| {
        html(
            "admin.component.value",
            json!({"value": value, "class": "c"}),
        )
    };
    assert_eq!(
        value(json!(true)),
        r#"<span class="admin-badge admin-badge--green">admin_list_bool_true</span>"#
    );
    assert_eq!(
        value(json!(false)),
        r#"<span class="admin-badge admin-badge--neutral">admin_list_bool_false</span>"#
    );
    assert_eq!(value(json!("<b>")), r#"<span class="c">&lt;b&gt;</span>"#);
    assert_eq!(value(json!(0)), r#"<span class="c">0</span>"#);
    for blank in [json!(null), json!("")] {
        assert_eq!(value(blank), r#"<span class="admin-text--muted">—</span>"#);
    }
}

#[test]
fn a_rich_value_is_formatted_only_in_full() {
    let value = |full: bool| {
        html(
            "admin.component.value",
            json!({"value": "<b>x</b>", "class": "c", "rich": true, "full": full}),
        )
    };
    assert_eq!(value(true), r#"<span class="c c--rich"><b>x</b></span>"#);
    assert_eq!(value(false), r#"<span class="c c--rich">x</span>"#);
}

#[test]
fn the_badges_of_an_account_and_of_a_group_keep_their_html() {
    let rank = |rank: &str| {
        html(
            "admin.component.rank_badge",
            json!({"account": {"rank": rank, "rank_label": "L"}}),
        )
    };
    for (key, color) in [
        ("superuser", "red"),
        ("director", "yellow"),
        ("admin", "blue"),
        ("membre", "neutral"),
    ] {
        assert_eq!(
            rank(key),
            format!(
                r#"<span class="admin-badge admin-badge--{color}" data-account-rank="{key}">L</span>"#
            )
        );
    }
    let groups = |groups: Value| {
        html(
            "admin.component.groups_badge",
            json!({"account": {"groups": groups}}),
        )
    };
    assert_eq!(
        groups(json!(["a", "b"])),
        r#"<span class="admin-badge admin-badge--neutral" data-account-group>a, b</span>"#
    );
    assert_eq!(
        groups(json!([])),
        r#"<span class="admin-text--muted">—</span>"#
    );
    assert_eq!(
        html("admin.component.taken_by_badge", json!({"taken_by": "bob"})),
        r#"<span class="admin-badge admin-badge--red" data-taken-by>admin_list_manager_pending (admin_list_taken_by bob)</span>"#
    );
}

#[test]
fn the_badge_of_an_action_names_it_in_every_language() {
    let badge = |action: &str| html("admin.component.action_badge", json!({"action": action}));
    for (action, color) in [
        ("create", "green"),
        ("update", "blue"),
        ("delete", "red"),
        ("rights", "blue"),
        ("rank", "blue"),
        ("groups", "blue"),
        ("transfer", "yellow"),
        ("reset_password", "neutral"),
    ] {
        assert_eq!(
            badge(action),
            format!(
                r#"<span data-action="{action}" class="admin-badge admin-badge--{color}">admin_history_badge_{action}</span>"#
            )
        );
    }
    assert_eq!(
        badge("mine"),
        r#"<span data-action="mine" class="admin-badge">mine</span>"#
    );
}

#[test]
fn a_button_keeps_its_html() {
    let name = "admin.component.button";
    assert_eq!(
        html(name, json!({"href": "/x", "label": "Go"})),
        r#"<a href="/x" class="btn btn-secondary">Go</a>"#
    );
    assert_eq!(
        html(
            name,
            json!({"href": "/x", "label": "Go", "kind": "primary", "icon": "add", "class": "k"})
        ),
        r##"<a href="/x" class="btn btn-primary k"><svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><use href="#pi-add"/></svg> Go</a>"##
    );
}

#[test]
fn a_form_of_one_button_sends_the_token_and_asks_when_told_to() {
    let name = "admin.component.action_form";
    assert_eq!(
        html(
            name,
            json!({"action": "/d", "form_name": "f", "label": "Go", "class": "k"})
        ),
        r#"<form method="POST" action="/d" class="admin-form--inline"><input type="hidden" name="csrf_token" value="tok" class="runique-csrf-field" ><input type="hidden" name="runique_form" value="f"><button type="submit" class="k">Go</button></form>"#
    );
    let asked = html(
        name,
        json!({"action": "/d", "form_name": "f", "label": "Go", "class": "k",
               "form_class": "own", "confirm": "Sure?", "icon": "trash"}),
    );
    assert!(asked.contains(r#"action="/d" class="own">"#), "{asked}");
    assert!(
        asked.contains(
            r##"<button type="submit" class="k" data-confirm-delete="Sure?"><svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true"><use href="#pi-trash"/></svg> Go</button>"##
        ),
        "{asked}"
    );
}

#[test]
fn an_empty_state_shows_what_it_is_given() {
    let name = "admin.component.empty_state";
    assert_eq!(
        html(name, json!({"title": "T"})),
        r#"<div class="admin-empty-state"><p class="admin-empty-state__title">T</p></div>"#
    );
    assert_eq!(
        html_with_body(
            name,
            json!({"title": "T", "description": "D", "icon": "link"}),
            "<i></i>"
        ),
        r##"<div class="admin-empty-state"><svg class="admin-empty-state__icon" viewBox="0 0 24 24" aria-hidden="true"><use href="#pi-link"/></svg><p class="admin-empty-state__title">T</p><p class="admin-empty-state__desc">D</p><i></i></div>"##
    );
}

#[test]
fn a_page_header_keeps_its_html() {
    let name = "admin.component.page_header";
    assert_eq!(
        html(name, json!({"title": "T"})),
        r#"<div class="admin-page__header"><div><h1 class="admin-page__title">T</h1></div></div>"#
    );
    assert_eq!(
        html_with_body(name, json!({"title": "T", "subtitle": "S"}), "<i></i>"),
        r#"<div class="admin-page__header"><div><h1 class="admin-page__title">T</h1><p class="admin-page__subtitle">S</p></div><i></i></div>"#
    );
    assert_eq!(
        html(name, json!({"title": "T", "plain": true})),
        r#"<header class="admin-page__header"><h1>T</h1></header>"#
    );
}

#[test]
fn the_arrows_of_a_pager_go_through_htmx_or_not() {
    let pager = json!({"page": 2, "page_count": 2, "previous_page_query": "?page=1", "next_page_query": null});
    let name = "admin.component.pager";
    assert_eq!(
        html(name, json!({"pager": pager})),
        r##"<div class="admin-pagination"><a href="?page=1" hx-get="?page=1" hx-target="#list-content" hx-swap="outerHTML" hx-push-url="true" class="btn btn-sm btn-secondary">&laquo;</a><span class="admin-pagination__info">2 / 2</span><span class="btn btn-sm btn-secondary disabled">&raquo;</span></div>"##
    );
    assert_eq!(
        html(name, json!({"pager": pager, "htmx": false})),
        r#"<div class="admin-pagination"><a href="?page=1" class="btn btn-sm btn-secondary">&laquo;</a><span class="admin-pagination__info">2 / 2</span></div>"#
    );
}

#[test]
fn a_new_page_size_keeps_the_rest_of_the_page() {
    let args = json!({
        "pager": {"size": 25, "size_param": "per_page", "size_options": [10, 25], "keep": [["q", "a"]]},
        "size_label": "Rows",
        "list_url": "/l",
    });
    assert_eq!(
        html("admin.component.page_size", args),
        r##"<form method="GET" action="" class="admin-list__size" hx-get="/l" hx-target="#list-content" hx-swap="outerHTML" hx-push-url="true" hx-trigger="change"><input type="hidden" name="q" value="a"><label class="admin-list__size-label"><span class="admin-list__size-text">Rows</span><select name="per_page" class="admin-list__size-select" title="Rows"><option value="10">10</option><option value="25" selected>25</option></select></label></form>"##
    );
}

#[test]
fn the_last_crumb_is_the_page_itself() {
    let name = "admin.component.breadcrumb";
    let crumbs = json!([{"label": "Notes", "href": "/l"}, {"label": "#1", "href": null}]);
    assert_eq!(
        html(name, json!({"crumbs": crumbs})),
        r#"<span class="admin-topbar__sep">/</span><a href="/l">Notes</a><span class="admin-topbar__sep">/</span><span>#1</span>"#
    );
    assert_eq!(html(name, json!({"crumbs": []})), "");
}

#[test]
fn the_menu_of_a_row_offers_the_links_it_is_given() {
    let menu = |edit: Value, delete: Value, create: Value| {
        html(
            "admin.component.row_menu",
            json!({
                "entry": {"id": 1, "links": {"detail": "/1", "edit": edit, "delete": delete}},
                "resource_links": {"create": create},
                "return_query": "a=b",
            }),
        )
    };
    let read_only = menu(json!(null), json!(null), json!(null));
    assert_eq!(read_only.matches("admin-menu__item").count(), 1);
    assert!(
        read_only.contains(r#"<a href="/1?return_query=a%3Db" class="admin-menu__item">"#),
        "{read_only}"
    );
    let full = menu(json!("/1/edit"), json!("/1/delete"), json!("/new"));
    for part in [
        r#"<a href="/1/edit" class="admin-menu__item">"#,
        r#"<a href="/new" class="admin-menu__item admin-menu__item--create-mobile">"#,
        r#"<div class="admin-menu__separator"></div><form method="POST" action="/1/delete" class="admin-menu__form">"#,
        r#"<input type="hidden" name="runique_form" value="admin_delete">"#,
        r#"class="admin-menu__item admin-menu__item--danger" data-confirm-delete="admin_list_confirm_delete">"#,
    ] {
        assert!(full.contains(part), "{part}: {full}");
    }
}

// ── Runique's own blocks ────────────────────────────────────────────────────

fn nav(history: Value) -> Value {
    json!({"dashboard": "/a/", "history": history, "logout": "/a/logout", "site": "/"})
}

/// The side menu on the list of the notes.
fn navbar(history: Value) -> String {
    html(
        "admin.block.navbar",
        json!({
            "nav": nav(history),
            "resources": [{"key": "notes", "title": "Notes", "list_url": "/a/notes/list"}],
            "site_title": "Site",
            "current_page": "list",
            "current_resource": "notes",
        }),
    )
}

fn nav_item(href: &str, active: &str, icon: &str, label: &str) -> String {
    format!(
        r##"<a href="{href}" class="admin-nav__item{active}"><svg class="admin-nav__icon" viewBox="0 0 24 24" aria-hidden="true"><use href="#pi-{icon}"/></svg><span class="admin-nav__label">{label}</span></a>"##
    )
}

#[test]
fn the_side_menu_keeps_its_html() {
    let dashboard = nav_item("/a/", "", "grid", "admin_base_dashboard");
    let notes = nav_item("/a/notes/list", " active", "paper", "Notes");
    let history = nav_item("/a/history", "", "clock", "admin_base_history");
    let expected = format!(
        r##"<aside class="admin-sidebar" id="adminSidebar"><div class="admin-sidebar__header"><div class="admin-sidebar__logo">R</div><span class="admin-sidebar__title">Site</span></div><nav class="admin-sidebar__nav">{dashboard}<div class="admin-nav__divider"></div><div class="admin-nav__section-label">admin_base_title</div>{notes}<div class="admin-nav__divider"></div>{history}</nav><div class="admin-sidebar__footer"><div class="admin-sidebar__footer-center"><button class="admin-sidebar__toggle" id="sidebarToggle" title="admin_base_toggle"><svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><use href="#pi-chevron-left"/></svg></button></div></div></aside><div class="admin-sidebar__overlay" id="sidebarOverlay"></div>"##
    );
    assert_eq!(navbar(json!("/a/history")), expected);
    assert!(!navbar(json!(null)).contains("admin_base_history"));
}

#[test]
fn the_top_bar_holds_the_theme_the_site_and_the_sign_out() {
    let args = json!({"nav": nav(json!(null)), "user": {"username": "alice"}});
    assert_eq!(
        html("admin.block.topbar", args),
        r##"<button type="button" class="admin-theme-toggle" id="themeToggle" aria-label="admin_base_theme_toggle" aria-pressed="false"><svg class="admin-theme-icon admin-theme-icon--sun" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><use href="#pi-sun"/></svg><svg class="admin-theme-icon admin-theme-icon--moon" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><use href="#pi-moon"/></svg></button><a href="/" class="btn btn-ghost btn-sm">admin_base_back_to_site</a><form method="POST" action="/a/logout" class="admin-logout__form"><input type="hidden" name="csrf_token" value="tok" class="runique-csrf-field" ><button type="submit" class="admin-topbar__user admin-logout__btn" title="admin_base_logout_title"><div class="admin-topbar__avatar"> alice </div><span>admin_base_logout_title</span></button></form>"##
    );
}

/// The top bar composed by a project: its own component, then Runique's.
#[test]
fn a_block_of_the_admin_is_composed_by_a_project() {
    let mut project = Replacements::default();
    project.compose(
        BlockEntry::of(admin::Block::Topbar),
        vec![
            own(
                "shop.component.stock",
                "{% component shop.component.stock(nav: map) %}<i>{{ nav.site }}</i>{% endcomponent %}",
            ),
            admin::Component::SiteLink.into(),
        ],
    );
    project.check_contents().unwrap();
    let tera = load(&project);
    project
        .check_signatures(&load(&Replacements::default()), &tera)
        .unwrap();
    project.check_bodies(&tera).unwrap();
    let args = json!({"nav": nav(json!(null)), "user": {"username": "alice"}});
    assert_eq!(
        render(&tera, "admin.block.topbar", &args, None),
        r#"<i>/</i><a href="/" class="btn btn-ghost btn-sm">admin_base_back_to_site</a>"#
    );
}

/// An icon of `size` pixels, as the pages write it.
fn svg(name: &str, size: u8) -> String {
    format!(
        r##"<svg viewBox="0 0 24 24" width="{size}" height="{size}" aria-hidden="true"><use href="#pi-{name}"/></svg>"##
    )
}

const TOKEN: &str =
    r#"<input type="hidden" name="csrf_token" value="tok" class="runique-csrf-field" >"#;

// ── The list ────────────────────────────────────────────────────────────────

#[test]
fn the_header_of_a_list_counts_its_rows_and_offers_what_the_account_may_do() {
    let header = |total: u64, links: Value, has_entries: bool| {
        html(
            "admin.block.list_header",
            json!({
                "resource": {"key": "notes", "title": "Notes"},
                "resource_links": links,
                "total": total,
                "has_entries": has_entries,
            }),
        )
    };
    let lock = svg("lock", 15);
    let add = svg("add", 15);
    assert_eq!(
        header(1, json!({"rights": "/r", "create": "/c"}), true),
        format!(
            r#"<div class="admin-page__header"><div><h1 class="admin-page__title">Notes</h1><p class="admin-page__subtitle">1 admin_list_entries_count_one</p></div><div class="admin-page__header-actions"><a href="/r" class="btn btn-secondary">{lock} admin_list_btn_rights</a><a href="/c" class="btn btn-primary admin-page__create-btn">{add} admin_list_btn_create</a></div></div>"#
        )
    );
    // An empty list has its button to create in the empty state.
    let empty = header(0, json!({"rights": null, "create": "/c"}), false);
    assert!(
        empty.contains("0 admin_list_entries_count_many</p>")
            && empty.contains(r#"<div class="admin-page__header-actions"></div>"#),
        "{empty}"
    );
}

#[test]
fn the_search_of_a_list_keeps_its_html() {
    let search = |list_search: Value, filters: Value| {
        html(
            "admin.block.list_search",
            json!({"list_search": list_search, "filters": filters}),
        )
    };
    let icon = svg("search", 14);
    let field = r##"hx-get="/l" hx-trigger="input changed delay:400ms" hx-include="closest form" hx-target="#list-results" hx-select="#list-results" hx-swap="outerHTML" hx-sync="this:replace" hx-push-url="true" >"##;
    assert_eq!(
        search(
            json!({"list_url": "/l", "search": "", "hidden": [], "clear_search_query": "?"}),
            json!({"shown": false, "active_count": 0}),
        ),
        format!(
            r#"<div class="admin-search__row"><form method="GET" action="" class="admin-search__form"><div class="admin-search__wrapper"><input type="text" name="search" value="" placeholder="admin_list_search_placeholder" class="admin-search__input" {field}<button type="submit" class="btn btn-secondary admin-search__btn">{icon}</button></div></form></div>"#
        )
    );
    let searched = search(
        json!({
            "list_url": "/l",
            "search": "abc",
            "hidden": [["sort_dir", "asc"], ["filter_kind", "a"]],
            "clear_search_query": "?&filter_kind=a",
        }),
        json!({"shown": true, "active_count": 2}),
    );
    let filter = svg("filter", 18);
    for part in [
        r#"<input type="hidden" name="sort_dir" value="asc"><input type="hidden" name="filter_kind" value="a">"#.to_string(),
        r#"<a href="?&amp;filter_kind=a" class="btn btn-secondary">✕</a>"#.to_string(),
        format!(r#"<button class="btn btn-ghost btn-icon admin-search__filter-toggle" id="mobileFilterToggle" type="button" aria-label="admin_list_filters">{filter}<span class="admin-search__filter-badge">2</span></button>"#),
    ] {
        assert!(searched.contains(&part), "{part}: {searched}");
    }
}

#[test]
fn the_bar_of_the_checked_rows_sends_the_token_and_what_it_offers() {
    let bulk = |action: Value| {
        html(
            "admin.block.list_bulk",
            json!({"bulk": {
                "action": action,
                "actions": [{"index": 0, "label": "Publish"}],
                "delete": true,
                "return_query": "page=2",
            }}),
        )
    };
    assert_eq!(
        bulk(json!("/b")),
        format!(
            r#"<form id="bulk-form" method="POST" action="/b">{TOKEN}<input type="hidden" name="runique_form" value="admin_bulk"><input type="hidden" name="bulk_action" id="bulk-action-input" value=""><input type="hidden" name="ids" id="bulk-ids-input" value=""><input type="hidden" name="return_query" value="page=2"><div id="bulk-action-bar" class="admin-group-action__bar"><span class="admin-group-action__info"><span id="bulk-count">0</span> admin_list_bulk_selected</span><div class="admin-group-action__btns"><button type="button" class="btn btn-sm btn-primary" data-bulk-action="a0">Publish</button><button type="button" class="btn btn-sm btn-danger" data-bulk-action="delete" data-confirm-message="admin_list_bulk_confirm_delete">admin_list_bulk_delete</button></div></div></form>"#
        )
    );
    assert_eq!(bulk(json!(null)), "");
}

#[test]
fn the_toolbar_of_a_list_checks_every_row_and_sorts() {
    let all_rows = |bulk: Value| {
        html(
            "admin.component.select_all",
            json!({"resource_links": {"bulk": bulk}}),
        )
    };
    assert_eq!(
        all_rows(json!("/b")),
        r#"<label class="admin-list__select-all"><input type="checkbox" id="bulk-check-all" title="admin_list_select_all"> admin_list_select_all </label>"#
    );
    assert_eq!(all_rows(json!(null)), "");

    let sort = |sorts: Value| html("admin.component.list_sort", json!({"sorts": sorts}));
    assert_eq!(
        sort(json!([
            {"label": "title", "qs": "?a", "active": true, "descending": true},
            {"label": "code", "qs": "?b", "active": false, "descending": false},
        ])),
        r##"<div class="admin-list__sort-bar"><a href="?a" hx-get="?a" hx-target="#list-content" hx-swap="outerHTML" hx-push-url="true" class="admin-table__sort-link active"> title <span class="admin-table__sort-indicator">▼</span></a><a href="?b" hx-get="?b" hx-target="#list-content" hx-swap="outerHTML" hx-push-url="true" class="admin-table__sort-link"> code </a></div>"##
    );
    assert_eq!(sort(json!([])), "");
}

#[test]
fn a_card_of_the_list_keeps_its_html() {
    let args = |bulk: Value| {
        json!({
            "entry": {
                "id": "7",
                "values": {"title": "T", "done": true, "size": 0},
                "links": {"detail": "/d", "edit": "/e", "delete": "/x"},
                "taken_by": null,
                "account": null,
            },
            "columns": [
                {"key": "title", "label": "title", "rich": false},
                {"key": "done", "label": "done", "rich": false},
                {"key": "size", "label": "size", "rich": false},
            ],
            "resource_links": {"bulk": bulk, "create": null},
            "return_query": "a=b",
        })
    };
    let name = "admin.component.list_card";
    let (eye, pen, trash) = (svg("eye", 14), svg("pen", 14), svg("trash", 14));
    let mut of_menu = args(json!("/b"));
    of_menu.as_object_mut().unwrap().remove("columns");
    let menu = html("admin.component.row_menu", of_menu);
    assert!(menu.starts_with(r#"<div class="admin-menu">"#), "{menu}");
    assert_eq!(
        html(name, args(json!("/b"))),
        format!(
            r#"<div class="admin-list__card"><div class="admin-list__card-header"><span class="admin-list__card-select"><input type="checkbox" class="admin-table__bulk-check" value="7"><span class="admin-badge--id">#7</span></span><span class="admin-list__card-title"><span class="admin-list__card-title-text">T</span></span><span class="admin-badge admin-list__flag admin-badge--green">done</span><div class="admin-list__card-actions admin-table__td-actions">{menu}</div></div><div class="admin-list__card-body"><div class="admin-list__field"><span class="admin-list__field-label">size</span><div class="admin-list__field-box"><span class="admin-list__field-value">0</span></div></div></div><div class="admin-list__card-footer"><a href="/d?return_query=a%3Db" class="admin-list__card-link">{eye} admin_list_btn_detail </a><a href="/e" class="admin-list__card-link">{pen} admin_list_btn_edit </a><form method="POST" action="/x" class="admin-list__card-delete">{TOKEN}<input type="hidden" name="runique_form" value="admin_delete"><button type="submit" class="admin-list__card-link admin-list__card-link--danger" data-confirm-delete="admin_list_confirm_delete">{trash} admin_list_btn_delete</button></form></div></div>"#
        )
    );
    // Without a grouped action, no box.
    let alone = html(name, args(json!(null)));
    assert!(!alone.contains("checkbox"), "{alone}");
}

#[test]
fn a_card_names_the_rank_the_groups_and_the_taker_of_its_row() {
    let card = html(
        "admin.component.list_card",
        json!({
            "entry": {
                "id": "1",
                "values": {"username": "alice", "bio": "<b>a</b>"},
                "links": {"detail": "/d", "edit": null, "delete": null},
                "taken_by": "carol",
                "account": {"rank": "admin", "rank_label": "Admin", "groups": ["g"]},
            },
            "columns": [
                {"key": "username", "label": "username", "rich": false},
                {"key": "bio", "label": "Biography", "rich": true},
            ],
            "resource_links": {},
        }),
    );
    for part in [
        r#"data-account-rank="admin">Admin</span>"#,
        "data-taken-by",
        r#"<span class="admin-list__field-label">Biography</span><div class="admin-list__field-box"><span class="admin-list__field-value admin-list__field-value--rich">a</span>"#,
        r#"<span class="admin-list__field-label">admin_list_groups_label</span><div class="admin-list__field-box"><span class="admin-badge admin-badge--neutral" data-account-group>g</span>"#,
        r#"<a href="/d" class="admin-list__card-link">"#,
    ] {
        assert!(card.contains(part), "{part}: {card}");
    }
    assert!(!card.contains("<form"), "nothing to delete: {card}");
}

#[test]
fn the_filters_of_a_list_keep_their_html() {
    let pager = json!({"page": 1, "size": 10, "size_param": "fsize", "size_options": [10], "keep": [], "previous_page_query": null, "next_page_query": null});
    let mut moved = pager.clone();
    moved["next_page_query"] = json!("?fpage_kind=2");
    let filters = |shown: bool| {
        html(
            "admin.block.list_filters",
            json!({"filters": {
                "shown": shown,
                "resource_key": "notes",
                "list_url": "/l",
                "active_count": 1,
                "size": pager,
                "groups": [
                    {"column": "kind", "label": "Kind", "clear": "?c", "options": [{"value": "a_b", "active": true, "qs": "?o"}], "pager": moved},
                    {"column": "code", "label": "Code", "clear": null, "options": [], "pager": pager},
                ],
            }}),
        )
    };
    assert_eq!(filters(false), "");
    let (right, down) = (
        svg("chevron-right", 16),
        svg("chevron-down", 12).replace("<svg ", r#"<svg class="admin-filter__chevron" "#),
    );
    let shown = filters(true);
    let start = format!(
        r##"<div class="admin-filter__overlay" id="filterOverlay"></div><aside class="admin-filter__sidebar" id="filterSidebar" data-resource="notes"><div class="admin-filter__header"><span class="admin-filter__title">admin_list_filters</span><button class="admin-filter__toggle" id="filterToggle" title="admin_list_filters_hide">{right}</button></div><div class="admin-filter__body"><div class="admin-filter__size"><form method="GET" action="" class="admin-list__size" hx-get="/l""##
    );
    assert!(shown.starts_with(&start), "{shown}");
    let groups = format!(
        r##"<div class="admin-filter__group" data-filter-col="kind"><button class="admin-filter__group-title" type="button" aria-expanded="true"> Kind {down}</button><div class="admin-filter__group-body"><a href="?c" hx-get="?c" hx-target="#list-content" hx-swap="outerHTML" hx-push-url="true" class="admin-filter__option admin-filter__option--clear">admin_list_filters_clear</a><a href="?o" hx-get="?o" hx-target="#list-content" hx-swap="outerHTML" hx-push-url="true" class="admin-filter__option admin-filter__option--active"> a b </a><div class="admin-filter__pager"><div class="admin-pagination">"##
    );
    assert!(shown.contains(&groups), "{shown}");
    assert_eq!(shown.matches("admin-filter__pager").count(), 1, "{shown}");
}

/// What the pages of a list with one row give its blocks.
fn list_args() -> Value {
    let row = json!({
        "id": "7",
        "values": {"title": "T"},
        "links": {"detail": "/d", "edit": null, "delete": null},
        "taken_by": null,
        "account": null,
    });
    json!({
        "entries": [row],
        "columns": [{"key": "title", "label": "Title", "rich": false}],
        "sorts": [{"label": "Title", "qs": "?a", "active": false, "descending": false}],
        "pager": pager(2),
        "resource_links": {"list": "/l", "bulk": "/b", "create": "/c"},
    })
}

fn pager(pages: u8) -> Value {
    json!({
        "page": 1, "page_count": pages, "size": 10, "size_param": "size",
        "size_options": [10, 25], "keep": [], "previous_page_query": null, "next_page_query": "?page=2",
    })
}

/// `name` given the `keys` of `args`.
fn part(name: &str, args: &Value, keys: &[&str]) -> String {
    let args = keys.iter().map(|key| (key.to_string(), args[*key].clone()));
    html(name, Value::Object(args.collect()))
}

#[test]
fn the_table_of_a_list_is_a_toolbar_and_a_card_a_row() {
    let args = list_args();
    let all_rows = part("admin.component.select_all", &args, &["resource_links"]);
    let sort = part("admin.component.list_sort", &args, &["sorts"]);
    let size = html(
        "admin.component.page_size",
        json!({"pager": pager(2), "size_label": "admin_list_per_page", "list_url": "/l"}),
    );
    let mut card = args.clone();
    card["entry"] = args["entries"][0].clone();
    let card = part(
        "admin.component.list_card",
        &card,
        &["entry", "columns", "resource_links"],
    );
    assert_eq!(
        html("admin.block.list_table", args.clone()),
        format!(
            r#"<div class="admin-card admin-card--flat"><div class="admin-list__toolbar">{all_rows}{sort}{size}</div><div class="admin-list__cards">{card}</div></div>"#
        )
    );
}

#[test]
fn an_empty_list_offers_to_create_the_first_row() {
    let empty = |create: Value| {
        let mut args = list_args();
        args["entries"] = json!([]);
        args["resource_links"]["create"] = create;
        html("admin.block.list_table", args)
    };
    let shown = empty(json!("/c"));
    for part in [
        r#"<p class="admin-empty-state__title">admin_list_empty_title</p><p class="admin-empty-state__desc">admin_list_empty_desc</p>"#,
        r#"<a href="/c" class="btn btn-primary mt-sm">admin_list_btn_create_first</a>"#,
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    assert!(!shown.contains("admin-list__toolbar"), "{shown}");
    assert!(!empty(json!(null)).contains("btn"));
}

#[test]
fn a_list_of_one_page_has_no_arrows() {
    let arrows = |pages: u8| {
        html(
            "admin.block.list_pagination",
            json!({"pager": pager(pages)}),
        )
    };
    assert_eq!(arrows(1), "");
    assert_eq!(
        arrows(2),
        html("admin.component.pager", json!({"pager": pager(2)}))
    );
}

// ── A row's page and the forms ──────────────────────────────────────────────

#[test]
fn the_title_of_a_row_names_its_model_and_its_key() {
    assert_eq!(
        html(
            "admin.component.detail_title",
            json!({"resource": {"title": "Notes"}, "object_id": "7"})
        ),
        r#"<div><h1 class="admin-page__title">admin_detail_title — Notes</h1><p class="admin-page__subtitle">admin_detail_entry_label #7</p></div>"#
    );
}

#[test]
fn the_buttons_of_a_row_are_the_links_it_is_given() {
    let actions = |actions: Value| html("admin.block.detail_actions", json!({"actions": actions}));
    let back = r#"<a href="/l" class="btn btn-secondary btn-sm">admin_detail_btn_list</a>"#;
    assert_eq!(
        actions(
            json!({"list_url": "/l", "edit": null, "reset_password": null, "rights": null, "rank": null})
        ),
        format!(r#"<div class="admin-page__actions">{back}</div>"#)
    );
    assert_eq!(
        actions(json!({
            "list_url": "/l",
            "edit": "/e",
            "reset_password": "/p",
            "rights": "/r",
            "rank": {"action": "/k", "object_id": "7", "choices": [["member", "Member"], ["admin", "Admin"]], "current": "admin"},
        })),
        format!(
            r#"<div class="admin-page__actions">{back}<a href="/e" class="btn btn-primary btn-sm">admin_detail_btn_edit</a><form method="POST" action="/p" class="admin-form--inline">{TOKEN}<input type="hidden" name="runique_form" value="admin_reset_password"><button type="submit" class="btn btn-secondary btn-sm">admin_detail_btn_reset_password</button></form><a href="/r" class="btn btn-secondary btn-sm">admin_detail_btn_rights</a><form method="POST" action="/k" class="admin-form--inline">{TOKEN}<input type="hidden" name="runique_form" value="admin_rank"><input type="hidden" name="ids" value="7"><select name="bulk_action" class="admin-search__input admin-search__input--sm"><option value="member" >Member</option><option value="admin" selected>Admin</option></select><button type="submit" class="btn btn-secondary btn-sm">admin_detail_btn_rank</button></form></div>"#
        )
    );
}

/// `data-admin-auto-init` starts the scripts of the page.
#[test]
fn the_header_of_a_row_is_its_title_and_its_buttons() {
    let args = json!({
        "resource": {"title": "Notes"},
        "object_id": "7",
        "actions": {"list_url": "/l", "edit": "/e", "reset_password": null, "rights": null, "rank": null},
    });
    let title = part(
        "admin.component.detail_title",
        &args,
        &["resource", "object_id"],
    );
    let actions = part("admin.block.detail_actions", &args, &["actions"]);
    assert_eq!(
        html("admin.block.detail_header", args),
        format!(r#"<div class="admin-page__header" data-admin-auto-init>{title}{actions}</div>"#)
    );
}

#[test]
fn the_columns_of_a_row_hide_a_password_and_format_a_rich_text() {
    let sheet = json!({
        "object_id": "7",
        "fields": [
            {"key": "bio", "label": "bio", "value": "<b>x</b>", "rich": true, "secret": false},
            {"key": "password", "label": "password", "value": "hash", "rich": false, "secret": true},
        ],
        "account": {"rank": "admin", "rank_label": "Admin", "groups": []},
    });
    let field = |label: &str, value: &str| {
        format!(
            r#"<div class="admin-detail__field"><span class="admin-detail__field-label">{label}</span><div class="admin-detail__field-box">{value}</div></div>"#
        )
    };
    let fields = [
        field("id", r#"<span class="admin-badge--id">#7</span>"#),
        field(
            "bio",
            r#"<span class="admin-detail__field-value admin-detail__field-value--rich"><b>x</b></span>"#,
        ),
        field("password", r#"<span class="admin-badge--id">••••••••</span>"#),
        field(
            "admin_list_rank_label",
            r#"<span class="admin-badge admin-badge--blue" data-account-rank="admin">Admin</span>"#,
        ),
        field(
            "admin_list_groups_label",
            r#"<span class="admin-text--muted">—</span>"#,
        ),
    ]
    .concat();
    assert_eq!(
        html("admin.block.detail_fields", json!({"sheet": sheet})),
        format!(
            r#"<div class="admin-card admin-detail__card"><div class="admin-card__header"><h2 class="admin-card__title">admin_detail_card_info</h2></div><div class="admin-detail__fields">{fields}</div></div>"#
        )
    );
}

#[test]
fn the_groups_of_an_account_are_boxes_sent_with_the_token() {
    let memberships =
        json!({"action": "/g", "groups": [["Editors", {"name": "g__1", "ticked": true}]]});
    assert_eq!(
        html(
            "admin.block.detail_groups",
            json!({"memberships": memberships})
        ),
        format!(
            r#"<div class="admin-card mt-sm"><div class="admin-card__header"><span class="admin-card__title">admin_detail_groups_title</span></div><div class="admin-card__body"><form method="POST" action="/g">{TOKEN}<input type="hidden" name="runique_form" value="admin_groups"><div class="admin-rights__table"><label class="admin-rights__box"><input type="checkbox" name="g__1" value="1" checked><span>Editors</span></label></div><button type="submit" class="btn btn-primary">admin_detail_btn_save_groups</button></form></div></div>"#
        )
    );
}

#[test]
fn a_group_waits_for_a_manager_or_is_handed_over() {
    let transfer =
        |transfer: Value| html("admin.block.detail_transfer", json!({"transfer": transfer}));
    assert_eq!(
        transfer(json!({"taken_by": "carol", "action": null, "receivers": []})),
        r#"<div class="admin-card mt-sm"><div class="admin-card__header"><span class="admin-card__title">admin_detail_transfer_title</span><span class="admin-badge admin-badge--red" data-taken-by>admin_list_manager_pending (admin_list_taken_by carol)</span></div></div>"#
    );
    assert_eq!(
        transfer(json!({"taken_by": null, "action": "/t", "receivers": [["3", "eve"]]})),
        r#"<div class="admin-card mt-sm"><div class="admin-card__header"><span class="admin-card__title">admin_detail_transfer_title</span></div><div class="admin-card__body"><form method="GET" action="/t"><select name="to" class="admin-search__input--sm"><option value="3">eve</option></select><button type="submit" class="btn btn-secondary btn-sm">admin_detail_btn_transfer</button></form></div></div>"#
    );
}

#[test]
fn deleting_a_row_is_confirmed_in_the_modal() {
    assert_eq!(
        html("admin.block.detail_danger", json!({"delete_url": "/x"})),
        format!(
            r#"<div class="admin-card admin-detail__danger"><div class="admin-card__header"><h2 class="admin-card__title">admin_detail_danger_title</h2></div><div class="admin-card__body"><p class="admin-detail__danger-desc">admin_detail_danger_desc</p><form method="POST" action="/x" class="admin-form--inline">{TOKEN}<input type="hidden" name="runique_form" value="admin_delete"><button type="submit" class="btn btn-danger btn-sm" data-confirm-delete="admin_detail_confirm_delete">admin_detail_btn_delete</button></form></div></div>"#
        )
    );
}

#[test]
fn a_form_shows_its_fields_or_says_it_has_none() {
    let fields = |form: Value| {
        html(
            "admin.component.form_fields",
            json!({"form_fields": form, "no_fields_label": "None"}),
        )
    };
    assert_eq!(
        fields(json!({"html": "<input name=\"a\">"})),
        r#"<div class="form-grid"><input name="a"></div>"#
    );
    assert_eq!(
        fields(json!({})),
        r#"<div class="form-grid"><p>None</p></div>"#
    );

    assert_eq!(
        html(
            "admin.component.form_actions",
            json!({"cancel_url": "/c", "cancel_label": "No", "submit_label": "Yes", "class": "mt-sm"})
        ),
        r#"<div class="admin-form__actions mt-sm"><a href="/c" class="btn btn-secondary">No</a><button type="submit" class="btn btn-primary">Yes</button></div>"#
    );
}

fn form_args() -> Value {
    json!({
        "form_fields": {"html": "<input name=\"a\">"},
        "form_action": "/save",
        "card_title": "New",
        "no_fields_label": "None",
        "cancel_url": "/c",
        "cancel_label": "No",
        "submit_label": "Yes",
    })
}

#[test]
fn a_form_is_a_card_around_its_fields_and_its_buttons() {
    assert_eq!(
        html("admin.block.form", form_args()),
        r#"<div class="admin-card admin-card--form" data-admin-auto-init><div class="admin-card__header"><h2>New</h2></div><div class="admin-card__body"><form method="POST" action="/save" enctype="multipart/form-data"><div class="form-grid"><input name="a"></div><div class="admin-form__actions"><a href="/c" class="btn btn-secondary">No</a><button type="submit" class="btn btn-primary">Yes</button></div></form></div></div>"#
    );
}

/// The token and the name of the form are in its fields.
#[test]
fn a_form_is_never_composed_without_its_fields() {
    let mut project = Replacements::default();
    project.compose(
        BlockEntry::of(admin::Block::Form),
        vec![admin::Component::FormActions.into()],
    );
    assert_eq!(
        project.check_contents(),
        Err(tf(
            error::BLOCK_COMPONENT_REQUIRED,
            &[
                "component::keys::admin::Block::Form",
                "admin.component.form_fields"
            ]
        ))
    );
}

// ── The dashboard and the history ───────────────────────────────────────────

#[test]
fn the_models_of_the_dashboard_show_their_count_or_a_dash() {
    let args = json!({"cards": [
        {"key": "notes", "title": "Notes", "list_url": "/n", "count": 0},
        {"key": "users", "title": "Users", "list_url": "/u", "count": null},
    ]});
    let card = |url: &str, title: &str, count: &str| {
        format!(
            r##"<a href="{url}" class="admin-stats__card"><div class="admin-stats__body"><span class="admin-stats__label">{title}</span><span class="admin-stats__value">{count}</span></div><span class="admin-stats__action"> admin_dashboard_btn_list <svg class="admin-stats__arrow" viewBox="0 0 24 24" aria-hidden="true"><use href="#pi-chevron-right"/></svg></span></a>"##
        )
    };
    assert_eq!(
        html("admin.block.dashboard_resources", args),
        format!(
            r#"<div class="admin-card admin-card--flat"><div class="admin-card__header"><h2 class="admin-card__title">admin_dashboard_card_resources</h2></div><div class="admin-card__body"><div class="admin-stats__grid">{}{}</div></div></div>"#,
            card("/n", "Notes", "0"),
            card("/u", "Users", "—"),
        )
    );
    assert_eq!(
        html("admin.block.dashboard_resources", json!({"cards": []})),
        ""
    );
}

#[test]
fn the_groups_of_the_dashboard_say_what_they_let_do() {
    let args = json!({"my_groups": [
        {"name": "Editors", "staff": true, "rights": [{"table": "Notes", "rights": "read"}]},
        {"name": "Readers", "staff": false, "rights": []},
    ]});
    assert_eq!(
        html("admin.block.dashboard_groups", args),
        r#"<div class="admin-card mt-sm" data-my-groups><div class="admin-card__header"><h2 class="admin-card__title">admin_dashboard_my_groups_title</h2></div><div class="admin-card__body"><div class="mt-sm"><strong>Editors</strong><span class="admin-badge admin-badge--blue">admin_dashboard_my_groups_staff</span><ul><li><span class="admin-text--muted">Notes :</span> read</li></ul></div><div class="mt-sm"><strong>Readers</strong><p class="admin-text--muted">admin_dashboard_my_groups_none</p></div></div></div>"#
    );
    assert_eq!(
        html("admin.block.dashboard_groups", json!({"my_groups": []})),
        ""
    );
}

#[test]
fn the_filters_of_the_history_keep_the_row_and_the_account() {
    let filters = |object: &str, active: bool| {
        html(
            "admin.block.history_filters",
            json!({"history_filters": {
                "history_url": "/h",
                "resources": [{"key": "notes", "title": "Notes"}],
                "actions": [["create", "Created"], ["rank", "Rank"]],
                "resource": "notes",
                "object": object,
                "action": "",
                "user": "",
                "active": active,
            }}),
        )
    };
    let selects = r#"<select name="resource" class="admin-search__input"><option value="">admin_history_all_resources</option><option value="notes" selected>Notes</option></select><select name="action" class="admin-search__input"><option value="">admin_history_all_actions</option><option value="create" >Created</option><option value="rank" >Rank</option></select>"#;
    let send =
        r#"<button type="submit" class="btn btn-secondary">admin_history_btn_filter</button>"#;
    assert_eq!(
        filters("", false),
        format!(
            r#"<form method="GET" action="/h" class="admin-search__row">{selects}{send}</form>"#
        )
    );
    assert_eq!(
        filters("7", true),
        format!(
            r#"<form method="GET" action="/h" class="admin-search__row">{selects}<input type="hidden" name="object" value="7">{send}<a href="/h" class="btn btn-ghost">admin_history_btn_reset</a></form>"#
        )
    );
}

#[test]
fn an_entry_of_the_history_keeps_its_html() {
    let entry = |label: Value, changes: Value| {
        json!({"entry": {
            "created_at": "2026-01-01",
            "username": "alice",
            "resource_title": "Notes",
            "object_pk": "7",
            "object_label": label,
            "action": "delete",
            "links": {"user": "/u", "object": "/o", "entry": changes},
        }})
    };
    let row = "admin.component.history_row";
    let badge = r#"<span data-action="delete" class="admin-badge admin-badge--red">admin_history_badge_delete</span>"#;
    assert_eq!(
        html(row, entry(json!("seed"), json!("/c"))),
        format!(
            r#"<tr><td>2026-01-01</td><td><a href="/u">alice</a></td><td>Notes</td><td><a href="/o"> seed </a></td><td>{badge}</td><td class="admin-table__td-actions"><a href="/c" class="btn btn-ghost btn-sm">admin_history_btn_entry</a></td></tr>"#
        )
    );
    let bare = html(row, entry(json!(null), json!(null)));
    assert!(
        bare.contains(r#"<a href="/o"> #7 </a>"#) && bare.contains(badge) && !bare.contains("btn"),
        "{bare}"
    );
    let title = html(
        "admin.component.history_title",
        entry(json!(null), json!(null)),
    );
    assert!(
        title.starts_with(
            r#"<div><h1 class="admin-page__title">Notes — #7</h1><p class="admin-page__subtitle">2026-01-01 · alice · <span"#
        ) && title.contains(badge),
        "{title}"
    );
}

#[test]
fn the_history_is_a_table_or_a_word() {
    let entry = json!({
        "created_at": "2026-01-01",
        "username": "alice",
        "resource_title": "Notes",
        "object_pk": "7",
        "object_label": null,
        "action": "delete",
        "links": {"user": "/u", "object": "/o", "entry": null},
    });
    let row = html("admin.component.history_row", json!({"entry": entry}));
    let history = |entries: Value| html("admin.block.history_table", json!({"entries": entries}));
    assert_eq!(
        history(json!([entry, entry])),
        format!(
            r#"<div class="admin-card"><div class="admin-table__wrapper"><table class="admin-table"><thead><tr><th>admin_history_th_date</th><th>admin_history_th_account</th><th>admin_history_th_resource</th><th>admin_history_th_object</th><th>admin_history_th_action</th><th></th></tr></thead><tbody>{row}{row}</tbody></table></div></div>"#
        )
    );
    assert_eq!(
        history(json!([])),
        r#"<div class="admin-card"><div class="admin-empty-state"><p class="admin-empty-state__title">admin_history_empty</p></div></div>"#
    );
}

#[test]
fn the_changes_of_an_entry_are_a_table_or_a_word() {
    let changes = |changes: Value| html("admin.block.history_changes", json!({"changes": changes}));
    assert_eq!(
        changes(json!([{"column": "owner_id", "old": "1", "new": "2"}])),
        r#"<div class="admin-card"><div class="admin-table__wrapper"><table class="admin-table admin-diff"><thead><tr><th>admin_history_th_column</th><th>admin_history_th_old</th><th>admin_history_th_new</th></tr></thead><tbody><tr><td class="admin-table__key">owner id</td><td>1</td><td>2</td></tr></tbody></table></div></div>"#
    );
    assert_eq!(
        changes(json!([])),
        r#"<div class="admin-card"><div class="admin-empty-state"><p class="admin-empty-state__title">admin_history_no_changes</p></div></div>"#
    );
}

// ── The rights, a transfer, the sign-in, the mails ──────────────────────────

#[test]
fn a_table_of_the_rights_leaves_empty_the_right_that_may_not_be_given() {
    let table = |columns: Value| {
        html(
            "admin.block.rights_table",
            json!({"table": {
                "key": "notes",
                "title": "Notes",
                "table": [["Read", {"name": "t__notes__read", "ticked": true}]],
                "columns": columns,
            }}),
        )
    };
    let start = r#"<div class="admin-card mt-sm admin-rights__card" id="rights-notes"><div class="admin-card__header"><span class="admin-card__title">Notes</span></div><div class="admin-card__body"><div class="admin-rights__table"><label class="admin-rights__box"><input type="checkbox" name="t__notes__read" value="1" checked><span>Read</span></label></div>"#;
    assert_eq!(table(json!([])), format!("{start}</div></div>"));
    assert_eq!(
        table(json!([{
            "column": "owner_id",
            "read": {"name": "c__r", "ticked": false},
            "create": null,
            "update": {"name": "c__u", "ticked": true},
        }])),
        format!(
            r#"{start}<div class="admin-rights__columns" role="table"><div class="admin-rights__row admin-rights__row--head" role="row"><span role="columnheader">admin_rights_th_column</span><span role="columnheader">admin_rights_col_read</span><span role="columnheader">admin_rights_col_create</span><span role="columnheader">admin_rights_col_update</span></div><div class="admin-rights__row" role="row"><span class="admin-rights__column" role="rowheader">owner id</span><label class="admin-rights__box" role="cell"><input type="checkbox" name="c__r" value="1" ><span class="admin-rights__label">admin_rights_col_read</span></label><span class="admin-rights__box" role="cell"></span><label class="admin-rights__box" role="cell"><input type="checkbox" name="c__u" value="1" checked><span class="admin-rights__label">admin_rights_col_update</span></label></div></div></div></div>"#
        )
    );
}

/// The token is in the frame: an empty composition still sends it.
#[test]
fn the_grid_of_the_rights_is_a_form_with_a_card_a_table() {
    let table = json!({"key": "notes", "title": "Notes", "table": [], "columns": []});
    let card = html("admin.block.rights_table", json!({"table": table}));
    let args = json!({
        "tables": [table, table],
        "form_action": "/save",
        "form_fields": {"html": "<input name=\"a\">"},
        "cancel_url": "/c",
    });
    let grid = |cards: &str| {
        format!(
            r#"<form method="POST" action="/save" class="admin-rights__form"><input name="a">{cards}<div class="admin-form__actions mt-sm"><a href="/c" class="btn btn-secondary">admin_rights_btn_cancel</a><button type="submit" class="btn btn-primary">admin_rights_btn_save</button></div></form>"#
        )
    };
    let name = "admin.block.rights_grid";
    assert_eq!(html(name, args.clone()), grid(&format!("{card}{card}")));

    let mut project = Replacements::default();
    project.compose(BlockEntry::of(admin::Block::RightsGrid), Vec::new());
    assert_eq!(render(&load(&project), name, &args, None), grid(""));
}

#[test]
fn the_tables_and_the_groups_of_the_rights_are_picked_from_lists() {
    let tables = json!({"tables": [{"key": "notes", "title": "Notes"}]});
    let link = r##"<a href="#rights-notes">Notes</a>"##;
    assert_eq!(
        html("admin.component.rights_menu", tables.clone()),
        format!(
            r#"<details class="admin-rights__menu"><summary class="btn btn-secondary btn-sm">admin_rights_go_to_table</summary><nav class="admin-rights__links" aria-label="admin_rights_toc">{link}</nav></details>"#
        )
    );
    assert_eq!(
        html("admin.component.rights_toc", tables),
        format!(
            r#"<nav class="admin-rights__toc" aria-label="admin_rights_toc"><p class="admin-rights__toc-title">admin_rights_toc</p><div class="admin-rights__links">{link}</div></nav>"#
        )
    );
    assert_eq!(
        html(
            "admin.component.group_select",
            json!({"group_select": {"action": "/s", "choices": [["1", "a"], ["2", "b"]], "current": "2", "sheet_url": "/g"}})
        ),
        r#"<form method="get" action="/s" class="admin-rights__select"><label for="rights-group">admin_rights_group_label</label><select id="rights-group" name="group" class="admin-search__input" data-autosubmit><option value="1" >a</option><option value="2" selected>b</option></select><button type="submit" class="btn btn-secondary">admin_rights_btn_show</button><a href="/g" class="btn btn-ghost">admin_rights_group_sheet</a></form>"#
    );
}

#[test]
fn a_transfer_sends_back_the_losses_it_shows() {
    let transfer = |lines: Value| {
        html(
            "admin.block.transfer",
            json!({
                "from": "alice", "to": "eve", "to_id": "5", "lines": lines,
                "shown": "a|b", "form_action": "/t", "detail_url": "/d",
            }),
        )
    };
    let start = r#"<div class="admin-card"><div class="admin-card__body"><p><span class="admin-text--muted">admin_transfer_from :</span> alice</p><p><span class="admin-text--muted">admin_transfer_to :</span> eve</p>"#;
    let form = format!(
        r#"<form method="POST" action="/t" class="mt-sm" id="transfer-form">{TOKEN}<input type="hidden" name="runique_form" value="admin_transfer"><input type="hidden" name="to" value="5"><input type="hidden" name="shown" value="a|b"><a href="/d" class="btn btn-ghost">admin_transfer_btn_cancel</a><button type="submit" class="btn btn-primary">admin_transfer_btn_confirm</button></form></div></div>"#
    );
    assert_eq!(
        transfer(json!([])),
        format!(r#"{start}<p class="mt-sm" data-no-loss>admin_transfer_no_loss</p>{form}"#)
    );
    assert_eq!(
        transfer(json!([
            {"name": "keep__0", "table": "Notes", "right": "Edit", "kept": true, "keepable": true},
            {"name": "keep__1", "table": "Groups", "right": "All", "kept": false, "keepable": false},
        ])),
        format!(
            r#"{start}<p class="mt-sm"><strong>admin_transfer_losses</strong></p><ul class="admin-transfer__lines" data-lines><li><label class="admin-transfer__line"><input type="checkbox" class="admin-transfer__keep" name="keep__0" value="1" form="transfer-form" checked><span>Notes — Edit</span><span class="admin-transfer__gained-right">admin_transfer_gained_right eve</span><span class="admin-transfer__lost-right">admin_transfer_lost_right</span></label></li><li><label class="admin-transfer__line"><input type="checkbox" class="admin-transfer__keep" name="keep__1" value="1" form="transfer-form" disabled><span>Groups — All</span><span class="admin-transfer__gained-right">admin_transfer_gained_right eve</span><span class="admin-transfer__lost-right">admin_transfer_lost_right</span></label></li></ul>{form}"#
        )
    );
}

fn sign_in(tera: &Tera, error: Value) -> String {
    render(
        tera,
        "admin.block.login",
        &json!({"site_title": "Site", "login": {"action": "/login", "site_url": "/", "error": error}}),
        None,
    )
}

#[test]
fn the_sign_in_keeps_its_html_and_says_why_it_failed() {
    let tera = load(&Replacements::default());
    let start = r#"<div class="login-wrapper"><div class="login-card"><div class="login-header"><div class="login-logo">R</div><h1 class="login-title">Site</h1><p class="login-subtitle">admin_login_subtitle</p></div>"#;
    let end = format!(
        r#"<form class="login-form" method="POST" action="/login">{TOKEN}<div class="form-group"><label class="form-label" for="username">admin_login_label_username</label><input class="form-input" type="text" id="username" name="username" value="" autocomplete="username" autofocus ></div><div class="form-group"><label class="form-label" for="password">admin_login_label_password</label><input class="form-input" type="password" id="password" name="password" autocomplete="current-password" ></div><button type="submit" class="btn btn-primary login-btn"> admin_login_btn_submit </button></form><a class="login-back" href="/">admin_login_back_to_site</a></div></div>"#
    );
    assert_eq!(sign_in(&tera, json!(null)), format!("{start}{end}"));
    assert_eq!(
        sign_in(&tera, json!("No <b>")),
        format!(r#"{start}<div class="alert alert-danger"> No &lt;b&gt; </div>{end}"#)
    );
}

/// A sign-in page without its form would lock everyone out.
#[test]
fn the_sign_in_page_is_never_composed_without_its_form() {
    let key = admin::Block::Login;
    let compose = |parts: Vec<crate::component::Part>| {
        let mut project = Replacements::default();
        project.compose(BlockEntry::of(key), parts);
        project.check_contents()
    };
    assert_eq!(compose(vec![admin::Component::LoginForm.into()]), Ok(()));
    assert_eq!(
        compose(vec![admin::Component::LoginBrand.into()]),
        Err(tf(
            error::BLOCK_COMPONENT_REQUIRED,
            &[
                "component::keys::admin::Block::Login",
                "admin.component.login_form"
            ]
        ))
    );
}

#[test]
fn a_mail_is_a_document_with_its_link_and_its_texts() {
    let args = json!({
        "username": "<al>", "reset_url": "https://s.example/r/1", "lang": "fr", "t_title": "Title",
        "t_greeting": "Hello", "t_body": "Body", "t_btn": "Go", "t_note": "Note",
    });
    for (name, greeting) in [
        (
            "email_reset",
            r##"Hello <strong class="email-name" style="color:#111827;">&lt;al&gt;</strong>,"##,
        ),
        ("email_welcome", "Hello &lt;al&gt;"),
    ] {
        let mail = html(&format!("admin.component.{name}"), args.clone());
        assert!(
            mail.starts_with(r#"<!DOCTYPE html><html lang="fr"><head>"#)
                && mail.ends_with("</html>"),
            "{mail}"
        );
        for part in [
            greeting,
            "<title>Title</title>",
            r#"<a href="https://s.example/r/1""#,
            "Body",
            "Go",
            "Note",
        ] {
            assert!(mail.contains(part), "{name}, {part}: {mail}");
        }
    }
}

/// The two files the mailer renders give the components all they ask for.
#[test]
fn the_mails_are_sent_through_their_components() {
    let tera = load(&Replacements::default());
    let mut context = Context::new();
    for name in [
        "username",
        "reset_url",
        "t_title",
        "t_greeting",
        "t_body",
        "t_btn",
        "t_note",
    ] {
        context.insert(name, name);
    }
    for file in [
        "admin/reset_password_email.html",
        "admin/user_created_email.html",
    ] {
        let mail = tera.render(file, &context).unwrap();
        assert!(
            mail.starts_with("<!DOCTYPE html>") && mail.contains(r#"<html lang="en">"#),
            "{file}: {mail}"
        );
    }
}

/// Closed components have no key: no project replaces them.
#[test]
fn the_closed_components_of_the_admin_are_known() {
    let closed: Vec<&str> = all()
        .filter(|c| c.key.is_none() && c.name.starts_with("admin."))
        .map(|c| c.name)
        .collect();
    assert_eq!(
        closed,
        [
            "admin.internal.burger",
            "admin.internal.icons",
            "admin.internal.modal",
            "admin.internal.stylesheets",
        ]
    );
}
