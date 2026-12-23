//! The components and the blocks of the admin: `admin.component.*` and
//! `admin.block.*`. A key exists once its template does.
use tera::ComponentArgType;

use super::{
    BlockEntry, BlockKey, Component as Entry, ComponentKey, Implicit, Part, sealed::Sealed,
};
use crate::admin::constants::ADMIN_MESSAGE_KEYS;

/// A component of the admin a project may replace. The replacement takes the
/// parameters of Runique's, or absorbs the ones it doesn't read with a last
/// `...rest`; the implicit ones (`@name`) are read from the page, and only
/// declared when used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Component {
    /// `admin.component.action_badge`: an action of the history.
    ActionBadge,
    /// `admin.component.action_form`: a button that posts, confirmed first or not.
    ActionForm,
    /// `admin.component.badge`: a word on a colored background.
    Badge,
    /// `admin.component.brand`: the site's name, at the top of the side menu.
    Brand,
    /// `admin.component.breadcrumb`: the path to the page, in the top bar.
    Breadcrumb,
    /// `admin.component.button`: a link shown as a button.
    Button,
    /// `admin.component.empty_state`: nothing to show, and why.
    EmptyState,
    /// `admin.component.groups_badge`: the groups of an account.
    GroupsBadge,
    /// `admin.component.icon`: a drawing, by its name.
    Icon,
    /// `admin.component.logout`: who is signed in, and the sign-out.
    Logout,
    /// `admin.component.nav_dashboard`: the menu's link to the dashboard.
    NavDashboard,
    /// `admin.component.nav_history`: the menu's link to the history.
    NavHistory,
    /// `admin.component.nav_item`: a link of the menu, called by the three others.
    NavItem,
    /// `admin.component.nav_resources`: the menu's links to the models.
    NavResources,
    /// `admin.component.page_header`: the title of a page, its buttons on the right.
    PageHeader,
    /// `admin.component.page_size`: how many rows a page shows.
    PageSize,
    /// `admin.component.pager`: the previous / next arrows.
    Pager,
    /// `admin.component.rank_badge`: the rank of an account.
    RankBadge,
    /// `admin.component.row_menu`: the menu of a row of the list.
    RowMenu,
    /// `admin.component.sidebar_toggle`: folds the side menu.
    SidebarToggle,
    /// `admin.component.site_link`: back to the site.
    SiteLink,
    /// `admin.component.taken_by_badge`: a group waiting for a responsable.
    TakenByBadge,
    /// `admin.component.theme_toggle`: light or dark.
    ThemeToggle,
    /// `admin.component.value`: the value of a column.
    Value,
}

/// A block of the admin: its frame is replaced by `.with_component(…)`, the
/// components in it by `.with_block(…)`. The pages still assemble the others
/// with `{% dev_block %}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Block {
    /// `admin.block.navbar`: the side menu, whole.
    Navbar,
    /// `admin.block.nav`: the links of the side menu.
    Nav,
    /// `admin.block.topbar`: the right of the top bar.
    Topbar,
}

/// The file `templates/admin/<folder>/<name>.html`, whose path gives the name
/// `admin.<folder>.<name>`.
macro_rules! admin_component {
    ($folder:literal, $name:literal, $key:expr) => {
        Entry {
            name: concat!("admin.", $folder, ".", $name),
            key: $key,
            file: None,
            content: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/templates/admin/",
                $folder,
                "/",
                $name,
                ".html"
            )),
            implicit,
        }
    };
}

/// A component a project may replace, under `Component::$variant`.
macro_rules! component {
    ($name:literal, $variant:ident) => {
        admin_component!(
            "component",
            $name,
            Some(concat!(
                "component::admin::Component::",
                stringify!($variant)
            ))
        )
    };
}

/// The frame of a block, under `Block::$variant`.
macro_rules! block {
    ($name:literal, $variant:ident) => {
        admin_component!(
            "block",
            $name,
            Some(concat!("component::admin::Block::", stringify!($variant)))
        )
    };
}

/// A component kept closed: what the scripts and the security of every page
/// rest on.
macro_rules! closed {
    ($name:literal) => {
        admin_component!("internal", $name, None)
    };
}

impl Component {
    const ALL: [Component; 24] = [
        Component::ActionBadge,
        Component::ActionForm,
        Component::Badge,
        Component::Brand,
        Component::Breadcrumb,
        Component::Button,
        Component::EmptyState,
        Component::GroupsBadge,
        Component::Icon,
        Component::Logout,
        Component::NavDashboard,
        Component::NavHistory,
        Component::NavItem,
        Component::NavResources,
        Component::PageHeader,
        Component::PageSize,
        Component::Pager,
        Component::RankBadge,
        Component::RowMenu,
        Component::SidebarToggle,
        Component::SiteLink,
        Component::TakenByBadge,
        Component::ThemeToggle,
        Component::Value,
    ];
}

impl Sealed for Component {}

impl ComponentKey for Component {
    fn component(self) -> Entry {
        match self {
            Component::ActionBadge => component!("action_badge", ActionBadge),
            Component::ActionForm => component!("action_form", ActionForm),
            Component::Badge => component!("badge", Badge),
            Component::Brand => component!("brand", Brand),
            Component::Breadcrumb => component!("breadcrumb", Breadcrumb),
            Component::Button => component!("button", Button),
            Component::EmptyState => component!("empty_state", EmptyState),
            Component::GroupsBadge => component!("groups_badge", GroupsBadge),
            Component::Icon => component!("icon", Icon),
            Component::Logout => component!("logout", Logout),
            Component::NavDashboard => component!("nav_dashboard", NavDashboard),
            Component::NavHistory => component!("nav_history", NavHistory),
            Component::NavItem => component!("nav_item", NavItem),
            Component::NavResources => component!("nav_resources", NavResources),
            Component::PageHeader => component!("page_header", PageHeader),
            Component::PageSize => component!("page_size", PageSize),
            Component::Pager => component!("pager", Pager),
            Component::RankBadge => component!("rank_badge", RankBadge),
            Component::RowMenu => component!("row_menu", RowMenu),
            Component::SidebarToggle => component!("sidebar_toggle", SidebarToggle),
            Component::SiteLink => component!("site_link", SiteLink),
            Component::TakenByBadge => component!("taken_by_badge", TakenByBadge),
            Component::ThemeToggle => component!("theme_toggle", ThemeToggle),
            Component::Value => component!("value", Value),
        }
    }
}

impl Block {
    const ALL: [Block; 3] = [Block::Navbar, Block::Nav, Block::Topbar];
}

impl Sealed for Block {}

impl ComponentKey for Block {
    fn component(self) -> Entry {
        match self {
            Block::Navbar => block!("navbar", Navbar),
            Block::Nav => block!("nav", Nav),
            Block::Topbar => block!("topbar", Topbar),
        }
    }
}

impl BlockKey for Block {
    fn parts(self) -> Vec<Part> {
        match self {
            Block::Navbar => vec![
                Component::Brand.into(),
                Block::Nav.into(),
                Component::SidebarToggle.into(),
            ],
            Block::Nav => vec![
                Component::NavDashboard.into(),
                Component::NavResources.into(),
                Component::NavHistory.into(),
            ],
            Block::Topbar => vec![
                Component::ThemeToggle.into(),
                Component::SiteLink.into(),
                Component::Logout.into(),
            ],
        }
    }
}

/// The components kept closed.
const CLOSED: [Entry; 4] = [
    closed!("burger"),
    closed!("icons"),
    closed!("modal"),
    closed!("stylesheets"),
];

/// Every component of the theme.
pub(super) fn components() -> impl Iterator<Item = Entry> {
    Component::ALL
        .into_iter()
        .map(ComponentKey::component)
        .chain(CLOSED)
}

/// Every block of the theme.
pub(super) fn blocks() -> Vec<BlockEntry> {
    Block::ALL.into_iter().map(BlockEntry::of).collect()
}

const fn everywhere(name: &'static str, arg_type: ComponentArgType) -> (&'static str, Implicit) {
    let every_page = true;
    (
        name,
        Implicit {
            arg_type,
            every_page,
        },
    )
}

/// Missing from the sign-in page, or from others: a replacement that reads it
/// without Runique's own doing so needs a default value.
const fn on_some_pages(name: &'static str, arg_type: ComponentArgType) -> (&'static str, Implicit) {
    let every_page = false;
    (
        name,
        Implicit {
            arg_type,
            every_page,
        },
    )
}

/// What the pages of the admin hold for the implicit parameters of a
/// component, the translated texts aside ([`ADMIN_MESSAGE_KEYS`]). A closed
/// list: a name goes from `on_some_pages` to `everywhere` with the code that
/// guarantees it.
const IMPLICITS: [(&str, Implicit); 20] = [
    everywhere("csrf_token", ComponentArgType::String),
    everywhere("csp_nonce", ComponentArgType::String),
    everywhere("lang", ComponentArgType::String),
    everywhere("current_path", ComponentArgType::String),
    everywhere("timezone", ComponentArgType::String),
    everywhere("icon_image", ComponentArgType::String),
    everywhere("og_image", ComponentArgType::String),
    everywhere("debug", ComponentArgType::Bool),
    everywhere("dev", ComponentArgType::Bool),
    everywhere("messages", ComponentArgType::Array),
    everywhere("static_runique", ComponentArgType::Map),
    everywhere("stylesheets", ComponentArgType::Array),
    everywhere("admin_prefix", ComponentArgType::String),
    everywhere("site_title", ComponentArgType::String),
    on_some_pages("current_user", ComponentArgType::Map),
    on_some_pages("nav", ComponentArgType::Map),
    on_some_pages("resources", ComponentArgType::Array),
    on_some_pages("current_resource", ComponentArgType::String),
    on_some_pages("current_page", ComponentArgType::String),
    on_some_pages("crumbs", ComponentArgType::Array),
];

/// The implicit parameter `name`, when a page of the admin may hold it: one
/// of [`IMPLICITS`], or a translated text, which only some pages have.
pub(super) fn implicit(name: &str) -> Option<Implicit> {
    let text = Implicit {
        arg_type: ComponentArgType::String,
        every_page: false,
    };
    IMPLICITS
        .into_iter()
        .find(|(variable, _)| *variable == name)
        .map(|(_, implicit)| implicit)
        .or_else(|| {
            ADMIN_MESSAGE_KEYS
                .iter()
                .any(|(variable, _)| *variable == name)
                .then_some(text)
        })
}
