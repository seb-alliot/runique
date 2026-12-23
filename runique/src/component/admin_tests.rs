use runique_i18n::keys::framework::build::error;
use serde_json::{Value, json};
use tera::{Context, Tera};

use super::{
    BlockEntry, ComponentKey, Replacements,
    admin::{self, implicit},
    all, own,
};
use crate::{
    admin::constants::ADMIN_MESSAGE_KEYS, config::RuniqueConfig, templates::loader::TemplateLoader,
    translation::tf,
};

const BADGE: &str = "component::admin::Component::Badge";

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
            assert_eq!(arg.arg_type(), Some(held.arg_type), "{}", component.name);
        }
    }
}

#[test]
fn a_replacement_reads_what_every_page_holds() {
    assert_eq!(check(""), Ok(()));
    assert_eq!(check(", @csrf_token: string, @lang"), Ok(()));
}

#[test]
fn a_replacement_gives_a_default_to_what_only_some_pages_hold() {
    for (required, optional, name) in [
        (", @nav: map", ", @nav: map = {}", "`nav`"),
        (
            ", @admin_list_btn_edit: string",
            r#", @admin_list_btn_edit: string = """#,
            "`admin_list_btn_edit`",
        ),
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
        ("dirigeant", "yellow"),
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
        r#"<span class="admin-badge admin-badge--red" data-taken-by>admin_list_responsable_pending (admin_list_taken_by bob)</span>"#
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
    let pager = json!({"page": 2, "page_count": 2, "prev_qs": "?page=1", "next_qs": null});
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
                "return_qs": "a=b",
            }),
        )
    };
    let read_only = menu(json!(null), json!(null), json!(null));
    assert_eq!(read_only.matches("admin-menu__item").count(), 1);
    assert!(
        read_only.contains(r#"<a href="/1?return_qs=a%3Db" class="admin-menu__item">"#),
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
