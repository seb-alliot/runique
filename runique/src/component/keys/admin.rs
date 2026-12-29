//! The components and the blocks of the admin: `admin.component.*` and
//! `admin.block.*`. A key exists once its template does.
use crate::admin::template::keys;
use crate::component::{
    BlockEntry, BlockKey, Component as Entry, ComponentKey, Implicit, Part,
    keys::component_key::sealed::Sealed,
};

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
    /// `admin.component.back_link`: back to the list, on a row's page.
    BackLink,
    /// `admin.component.badge`: a word on a colored background.
    Badge,
    /// `admin.component.brand`: the site's name, at the top of the side menu.
    Brand,
    /// `admin.component.breadcrumb`: the path to the page, in the top bar.
    Breadcrumb,
    /// `admin.component.bulk_actions`: the declared actions on the checked rows.
    BulkActions,
    /// `admin.component.bulk_delete`: deletes the checked rows, once confirmed.
    BulkDelete,
    /// `admin.component.button`: a link shown as a button.
    Button,
    /// `admin.component.change_row`: a column an entry changed.
    ChangeRow,
    /// `admin.component.delete_form`: deletes the row, once confirmed.
    DeleteForm,
    /// `admin.component.detail_account`: the rank and the groups of an account.
    DetailAccount,
    /// `admin.component.detail_columns`: the columns of the row, by `field_row`.
    DetailColumns,
    /// `admin.component.detail_id`: the key of the row, among its columns.
    DetailId,
    /// `admin.component.detail_title`: the name of a model and the key of the row.
    DetailTitle,
    /// `admin.component.edit_link`: the way to edit the row.
    EditLink,
    /// `admin.component.email_reset`: the mail to choose another password.
    EmailReset,
    /// `admin.component.email_welcome`: the mail to an account the staff just created.
    EmailWelcome,
    /// `admin.component.empty_state`: nothing to show, and why.
    EmptyState,
    /// `admin.component.field_row`: a column of a row: its label, its value.
    FieldRow,
    /// `admin.component.filter_group`: the values of a filtered column.
    FilterGroup,
    /// `admin.component.filter_groups`: the filters of a list, by `filter_group`.
    FilterGroups,
    /// `admin.component.filter_size`: how many values each filter shows.
    FilterSize,
    /// `admin.component.filter_toggle`: opens the filters on mobile.
    FilterToggle,
    /// `admin.component.form_actions`: cancel, or send the form.
    FormActions,
    /// `admin.component.form_fields`: the fields of a form, its token included.
    FormFields,
    /// `admin.component.group_card`: one of the account's groups, on the dashboard.
    GroupCard,
    /// `admin.component.group_select`: picks another group's rights.
    GroupSelect,
    /// `admin.component.groups_badge`: the groups of an account.
    GroupsBadge,
    /// `admin.component.history_action_select`: narrows the history to an action.
    HistoryActionSelect,
    /// `admin.component.history_resource_select`: narrows the history to a model.
    HistoryResourceSelect,
    /// `admin.component.history_row`: an entry of the history.
    HistoryRow,
    /// `admin.component.history_title`: the row an entry is about.
    HistoryTitle,
    /// `admin.component.icon`: a drawing, by its name.
    Icon,
    /// `admin.component.list_actions`: the buttons of a list: the groups' rights, create.
    ListActions,
    /// `admin.component.list_card`: a row of a list, in its card.
    ListCard,
    /// `admin.component.list_sort`: the columns a list sorts on.
    ListSort,
    /// `admin.component.list_title`: the name of a model, and how many rows match.
    ListTitle,
    /// `admin.component.login_brand`: the site's name, on the sign-in page.
    LoginBrand,
    /// `admin.component.login_form`: the sign-in.
    LoginForm,
    /// `admin.component.logout`: who is signed in, and the sign-out.
    Logout,
    /// `admin.component.memberships_form`: puts an account in groups, or takes it out.
    MembershipsForm,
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
    /// `admin.component.rank_form`: gives an account another rank.
    RankForm,
    /// `admin.component.reset_password_form`: mails an account the link to choose a password.
    ResetPasswordForm,
    /// `admin.component.rights_box`: a box to tick, with its label.
    RightsBox,
    /// `admin.component.rights_link`: the way to the rights of an admin or a group.
    RightsLink,
    /// `admin.component.rights_menu`: the tables of the rights grid, on a narrow screen.
    RightsMenu,
    /// `admin.component.rights_row`: a column of the rights grid.
    RightsRow,
    /// `admin.component.rights_toc`: the tables of the rights grid, on a wide screen.
    RightsToc,
    /// `admin.component.row_menu`: the menu of a row of the list.
    RowMenu,
    /// `admin.component.search_field`: the search of a list.
    SearchField,
    /// `admin.component.select_all`: checks every row of the page.
    SelectAll,
    /// `admin.component.sidebar_toggle`: folds the side menu.
    SidebarToggle,
    /// `admin.component.site_link`: back to the site.
    SiteLink,
    /// `admin.component.stat_card`: a model on the dashboard, and how many rows it has.
    StatCard,
    /// `admin.component.taken_by_badge`: a group waiting for a responsable.
    TakenByBadge,
    /// `admin.component.theme_toggle`: light or dark.
    ThemeToggle,
    /// `admin.component.transfer_form`: picks who a group is handed to.
    TransferForm,
    /// `admin.component.transfer_line`: a right at stake in a transfer.
    TransferLine,
    /// `admin.component.value`: the value of a column.
    Value,
}

/// A block of the admin: its frame is replaced by `.with_component(…)`, the
/// components in it by `.with_block(…)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Block {
    /// `admin.block.navbar`: the side menu, whole.
    Navbar,
    /// `admin.block.nav`: the links of the side menu.
    Nav,
    /// `admin.block.topbar`: the right of the top bar.
    Topbar,
    /// `admin.block.list_header`: the title of a list and its buttons.
    ListHeader,
    /// `admin.block.list_search`: the search and the filters' button.
    ListSearch,
    /// `admin.block.list_bulk`: the bar of the checked rows.
    ListBulk,
    /// `admin.block.list_filters`: the filters of a list.
    ListFilters,
    /// `admin.block.list_table`: the rows of a list, under `list_toolbar`.
    ListTable,
    /// `admin.block.list_toolbar`: above the rows: check them, sort them, how many.
    ListToolbar,
    /// `admin.block.list_pagination`: the previous / next page of a list.
    ListPagination,
    /// `admin.block.detail_header`: the title of a row's page, and its buttons.
    DetailHeader,
    /// `admin.block.detail_actions`: the buttons of a row's page.
    DetailActions,
    /// `admin.block.detail_fields`: the columns of a row.
    DetailFields,
    /// `admin.block.detail_groups`: the groups of an account.
    DetailGroups,
    /// `admin.block.detail_transfer`: the responsable of a group.
    DetailTransfer,
    /// `admin.block.detail_danger`: deleting the row, set apart.
    DetailDanger,
    /// `admin.block.form`: the create and the edit form. It needs `form_fields`.
    Form,
    /// `admin.block.dashboard_groups`: the account's own groups.
    DashboardGroups,
    /// `admin.block.dashboard_resources`: the models, one card each.
    DashboardResources,
    /// `admin.block.history_filters`: what narrows the history.
    HistoryFilters,
    /// `admin.block.history_table`: the entries of the history.
    HistoryTable,
    /// `admin.block.history_changes`: what an entry changed.
    HistoryChanges,
    /// `admin.block.rights_grid`: the form of the rights, a table after the other.
    RightsGrid,
    /// `admin.block.rights_table`: a table of the rights grid.
    RightsTable,
    /// `admin.block.transfer`: handing a group over.
    Transfer,
    /// `admin.block.login`: the sign-in page. It needs `login_form`.
    Login,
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
                "component::keys::admin::Component::",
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
            Some(concat!(
                "component::keys::admin::Block::",
                stringify!($variant)
            ))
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
    pub(crate) const ALL: [Component; 68] = [
        Component::ActionBadge,
        Component::ActionForm,
        Component::BackLink,
        Component::Badge,
        Component::Brand,
        Component::Breadcrumb,
        Component::BulkActions,
        Component::BulkDelete,
        Component::Button,
        Component::ChangeRow,
        Component::DeleteForm,
        Component::DetailAccount,
        Component::DetailColumns,
        Component::DetailId,
        Component::DetailTitle,
        Component::EditLink,
        Component::EmailReset,
        Component::EmailWelcome,
        Component::EmptyState,
        Component::FieldRow,
        Component::FilterGroup,
        Component::FilterGroups,
        Component::FilterSize,
        Component::FilterToggle,
        Component::FormActions,
        Component::FormFields,
        Component::GroupCard,
        Component::GroupSelect,
        Component::GroupsBadge,
        Component::HistoryActionSelect,
        Component::HistoryResourceSelect,
        Component::HistoryRow,
        Component::HistoryTitle,
        Component::Icon,
        Component::ListActions,
        Component::ListCard,
        Component::ListSort,
        Component::ListTitle,
        Component::LoginBrand,
        Component::LoginForm,
        Component::Logout,
        Component::MembershipsForm,
        Component::NavDashboard,
        Component::NavHistory,
        Component::NavItem,
        Component::NavResources,
        Component::PageHeader,
        Component::PageSize,
        Component::Pager,
        Component::RankBadge,
        Component::RankForm,
        Component::ResetPasswordForm,
        Component::RightsBox,
        Component::RightsLink,
        Component::RightsMenu,
        Component::RightsRow,
        Component::RightsToc,
        Component::RowMenu,
        Component::SearchField,
        Component::SelectAll,
        Component::SidebarToggle,
        Component::SiteLink,
        Component::StatCard,
        Component::TakenByBadge,
        Component::ThemeToggle,
        Component::TransferForm,
        Component::TransferLine,
        Component::Value,
    ];
}

impl Sealed for Component {}

impl ComponentKey for Component {
    fn component(self) -> Entry {
        match self {
            Component::ActionBadge => component!("action_badge", ActionBadge),
            Component::ActionForm => component!("action_form", ActionForm),
            Component::BackLink => component!("back_link", BackLink),
            Component::Badge => component!("badge", Badge),
            Component::Brand => component!("brand", Brand),
            Component::Breadcrumb => component!("breadcrumb", Breadcrumb),
            Component::BulkActions => component!("bulk_actions", BulkActions),
            Component::BulkDelete => component!("bulk_delete", BulkDelete),
            Component::Button => component!("button", Button),
            Component::ChangeRow => component!("change_row", ChangeRow),
            Component::DeleteForm => component!("delete_form", DeleteForm),
            Component::DetailAccount => component!("detail_account", DetailAccount),
            Component::DetailColumns => component!("detail_columns", DetailColumns),
            Component::DetailId => component!("detail_id", DetailId),
            Component::DetailTitle => component!("detail_title", DetailTitle),
            Component::EditLink => component!("edit_link", EditLink),
            Component::EmailReset => component!("email_reset", EmailReset),
            Component::EmailWelcome => component!("email_welcome", EmailWelcome),
            Component::EmptyState => component!("empty_state", EmptyState),
            Component::FieldRow => component!("field_row", FieldRow),
            Component::FilterGroup => component!("filter_group", FilterGroup),
            Component::FilterGroups => component!("filter_groups", FilterGroups),
            Component::FilterSize => component!("filter_size", FilterSize),
            Component::FilterToggle => component!("filter_toggle", FilterToggle),
            Component::FormActions => component!("form_actions", FormActions),
            Component::FormFields => component!("form_fields", FormFields),
            Component::GroupCard => component!("group_card", GroupCard),
            Component::GroupSelect => component!("group_select", GroupSelect),
            Component::GroupsBadge => component!("groups_badge", GroupsBadge),
            Component::HistoryActionSelect => {
                component!("history_action_select", HistoryActionSelect)
            }
            Component::HistoryResourceSelect => {
                component!("history_resource_select", HistoryResourceSelect)
            }
            Component::HistoryRow => component!("history_row", HistoryRow),
            Component::HistoryTitle => component!("history_title", HistoryTitle),
            Component::Icon => component!("icon", Icon),
            Component::ListActions => component!("list_actions", ListActions),
            Component::ListCard => component!("list_card", ListCard),
            Component::ListSort => component!("list_sort", ListSort),
            Component::ListTitle => component!("list_title", ListTitle),
            Component::LoginBrand => component!("login_brand", LoginBrand),
            Component::LoginForm => component!("login_form", LoginForm),
            Component::Logout => component!("logout", Logout),
            Component::MembershipsForm => component!("memberships_form", MembershipsForm),
            Component::NavDashboard => component!("nav_dashboard", NavDashboard),
            Component::NavHistory => component!("nav_history", NavHistory),
            Component::NavItem => component!("nav_item", NavItem),
            Component::NavResources => component!("nav_resources", NavResources),
            Component::PageHeader => component!("page_header", PageHeader),
            Component::PageSize => component!("page_size", PageSize),
            Component::Pager => component!("pager", Pager),
            Component::RankBadge => component!("rank_badge", RankBadge),
            Component::RankForm => component!("rank_form", RankForm),
            Component::ResetPasswordForm => component!("reset_password_form", ResetPasswordForm),
            Component::RightsBox => component!("rights_box", RightsBox),
            Component::RightsLink => component!("rights_link", RightsLink),
            Component::RightsMenu => component!("rights_menu", RightsMenu),
            Component::RightsRow => component!("rights_row", RightsRow),
            Component::RightsToc => component!("rights_toc", RightsToc),
            Component::RowMenu => component!("row_menu", RowMenu),
            Component::SearchField => component!("search_field", SearchField),
            Component::SelectAll => component!("select_all", SelectAll),
            Component::SidebarToggle => component!("sidebar_toggle", SidebarToggle),
            Component::SiteLink => component!("site_link", SiteLink),
            Component::StatCard => component!("stat_card", StatCard),
            Component::TakenByBadge => component!("taken_by_badge", TakenByBadge),
            Component::ThemeToggle => component!("theme_toggle", ThemeToggle),
            Component::TransferForm => component!("transfer_form", TransferForm),
            Component::TransferLine => component!("transfer_line", TransferLine),
            Component::Value => component!("value", Value),
        }
    }
}

impl Block {
    pub(crate) const ALL: [Block; 26] = [
        Block::Navbar,
        Block::Nav,
        Block::Topbar,
        Block::ListHeader,
        Block::ListSearch,
        Block::ListBulk,
        Block::ListFilters,
        Block::ListTable,
        Block::ListToolbar,
        Block::ListPagination,
        Block::DetailHeader,
        Block::DetailActions,
        Block::DetailFields,
        Block::DetailGroups,
        Block::DetailTransfer,
        Block::DetailDanger,
        Block::Form,
        Block::DashboardGroups,
        Block::DashboardResources,
        Block::HistoryFilters,
        Block::HistoryTable,
        Block::HistoryChanges,
        Block::RightsGrid,
        Block::RightsTable,
        Block::Transfer,
        Block::Login,
    ];
}

impl Sealed for Block {}

impl ComponentKey for Block {
    fn component(self) -> Entry {
        match self {
            Block::Navbar => block!("navbar", Navbar),
            Block::Nav => block!("nav", Nav),
            Block::Topbar => block!("topbar", Topbar),
            Block::ListHeader => block!("list_header", ListHeader),
            Block::ListSearch => block!("list_search", ListSearch),
            Block::ListBulk => block!("list_bulk", ListBulk),
            Block::ListFilters => block!("list_filters", ListFilters),
            Block::ListTable => block!("list_table", ListTable),
            Block::ListToolbar => block!("list_toolbar", ListToolbar),
            Block::ListPagination => block!("list_pagination", ListPagination),
            Block::DetailHeader => block!("detail_header", DetailHeader),
            Block::DetailActions => block!("detail_actions", DetailActions),
            Block::DetailFields => block!("detail_fields", DetailFields),
            Block::DetailGroups => block!("detail_groups", DetailGroups),
            Block::DetailTransfer => block!("detail_transfer", DetailTransfer),
            Block::DetailDanger => block!("detail_danger", DetailDanger),
            Block::Form => block!("form", Form),
            Block::DashboardGroups => block!("dashboard_groups", DashboardGroups),
            Block::DashboardResources => block!("dashboard_resources", DashboardResources),
            Block::HistoryFilters => block!("history_filters", HistoryFilters),
            Block::HistoryTable => block!("history_table", HistoryTable),
            Block::HistoryChanges => block!("history_changes", HistoryChanges),
            Block::RightsGrid => block!("rights_grid", RightsGrid),
            Block::RightsTable => block!("rights_table", RightsTable),
            Block::Transfer => block!("transfer", Transfer),
            Block::Login => block!("login", Login),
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
            Block::ListHeader => vec![Component::ListTitle.into(), Component::ListActions.into()],
            Block::ListSearch => vec![
                Component::SearchField.into(),
                Component::FilterToggle.into(),
            ],
            Block::ListBulk => vec![Component::BulkActions.into(), Component::BulkDelete.into()],
            Block::ListFilters => {
                vec![Component::FilterSize.into(), Component::FilterGroups.into()]
            }
            Block::ListTable => vec![Component::ListCard.into()],
            Block::ListToolbar => vec![
                Component::SelectAll.into(),
                Component::ListSort.into(),
                Component::PageSize.into(),
            ],
            Block::ListPagination => vec![Component::Pager.into()],
            Block::DetailHeader => {
                vec![Component::DetailTitle.into(), Block::DetailActions.into()]
            }
            Block::DetailActions => vec![
                Component::BackLink.into(),
                Component::EditLink.into(),
                Component::ResetPasswordForm.into(),
                Component::RightsLink.into(),
                Component::RankForm.into(),
            ],
            Block::DetailFields => vec![
                Component::DetailId.into(),
                Component::DetailColumns.into(),
                Component::DetailAccount.into(),
            ],
            Block::DetailGroups => vec![Component::MembershipsForm.into()],
            Block::DetailTransfer => vec![Component::TransferForm.into()],
            Block::DetailDanger => vec![Component::DeleteForm.into()],
            Block::Form => vec![Component::FormFields.into(), Component::FormActions.into()],
            Block::DashboardGroups => vec![Component::GroupCard.into()],
            Block::DashboardResources => vec![Component::StatCard.into()],
            Block::HistoryFilters => vec![
                Component::HistoryResourceSelect.into(),
                Component::HistoryActionSelect.into(),
            ],
            Block::HistoryTable => vec![Component::HistoryRow.into()],
            Block::HistoryChanges => vec![Component::ChangeRow.into()],
            Block::RightsGrid => vec![Block::RightsTable.into()],
            Block::RightsTable => vec![Component::RightsRow.into()],
            Block::Transfer => vec![Component::TransferLine.into()],
            Block::Login => vec![Component::LoginBrand.into(), Component::LoginForm.into()],
        }
    }

    fn required(self) -> Vec<Part> {
        match self {
            Block::Login => vec![Component::LoginForm.into()],
            // The form's token and its name are in its fields.
            Block::Form => vec![Component::FormFields.into()],
            _ => Vec::new(),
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
pub(in crate::component) fn components() -> impl Iterator<Item = Entry> {
    Component::ALL
        .into_iter()
        .map(ComponentKey::component)
        .chain(CLOSED)
}

/// Every block of the theme.
pub(in crate::component) fn blocks() -> Vec<BlockEntry> {
    Block::ALL.into_iter().map(BlockEntry::of).collect()
}

/// The implicit parameter `name`, when a page of the admin holds it. That every
/// page showing the component does is seen when they are tried at startup
/// ([`trial`](crate::admin::template::trial)).
pub(in crate::component) fn implicit(name: &str) -> Option<Implicit> {
    keys::held(name).map(|arg_type| Implicit { arg_type })
}
