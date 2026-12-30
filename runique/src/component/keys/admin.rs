//! The components and the blocks of the admin: `admin.component.*` and
//! `admin.block.*`. A key exists once its template does.
use crate::admin::template::keys;
use crate::component::{
    BlockEntry, BlockKey, Component as Entry, ComponentKey, Implicit, Part,
    keys::component_key::{component_keys, entry},
};

component_keys! {
    /// A component of the admin a project may replace. The replacement takes the
    /// parameters of Runique's, or absorbs the ones it doesn't read with a last
    /// `...rest`; the implicit ones (`@name`) are read from the page, and only
    /// declared when used.
    Component in "admin" / "component" {
        /// an action of the history.
        ActionBadge => "action_badge",
        /// a button that posts, confirmed first or not.
        ActionForm => "action_form",
        /// back to the list, on a row's page.
        BackLink => "back_link",
        /// a word on a colored background.
        Badge => "badge",
        /// the site's name, at the top of the side menu.
        Brand => "brand",
        /// the path to the page, in the top bar.
        Breadcrumb => "breadcrumb",
        /// the declared actions on the checked rows.
        BulkActions => "bulk_actions",
        /// deletes the checked rows, once confirmed.
        BulkDelete => "bulk_delete",
        /// a link shown as a button.
        Button => "button",
        /// a column an entry changed.
        ChangeRow => "change_row",
        /// deletes the row, once confirmed.
        DeleteForm => "delete_form",
        /// the rank and the groups of an account.
        DetailAccount => "detail_account",
        /// the columns of the row, by `field_row`.
        DetailColumns => "detail_columns",
        /// the key of the row, among its columns.
        DetailId => "detail_id",
        /// the name of a model and the key of the row.
        DetailTitle => "detail_title",
        /// the way to edit the row.
        EditLink => "edit_link",
        /// the mail to choose another password.
        EmailReset => "email_reset",
        /// the mail to an account the staff just created.
        EmailWelcome => "email_welcome",
        /// nothing to show, and why.
        EmptyState => "empty_state",
        /// a column of a row: its label, its value.
        FieldRow => "field_row",
        /// the values of a filtered column.
        FilterGroup => "filter_group",
        /// the filters of a list, by `filter_group`.
        FilterGroups => "filter_groups",
        /// how many values each filter shows.
        FilterSize => "filter_size",
        /// opens the filters on mobile.
        FilterToggle => "filter_toggle",
        /// cancel, or send the form.
        FormActions => "form_actions",
        /// the fields of a form, its token included.
        FormFields => "form_fields",
        /// one of the account's groups, on the dashboard.
        GroupCard => "group_card",
        /// picks another group's rights.
        GroupSelect => "group_select",
        /// the groups of an account.
        GroupsBadge => "groups_badge",
        /// narrows the history to an action.
        HistoryActionSelect => "history_action_select",
        /// narrows the history to a model.
        HistoryResourceSelect => "history_resource_select",
        /// an entry of the history.
        HistoryRow => "history_row",
        /// the row an entry is about.
        HistoryTitle => "history_title",
        /// a drawing, by its name.
        Icon => "icon",
        /// the buttons of a list: the groups' rights, create.
        ListActions => "list_actions",
        /// a row of a list, in its card.
        ListCard => "list_card",
        /// the columns a list sorts on.
        ListSort => "list_sort",
        /// the name of a model, and how many rows match.
        ListTitle => "list_title",
        /// the site's name, on the sign-in page.
        LoginBrand => "login_brand",
        /// the sign-in.
        LoginForm => "login_form",
        /// who is signed in, and the sign-out.
        Logout => "logout",
        /// puts an account in groups, or takes it out.
        MembershipsForm => "memberships_form",
        /// the menu's link to the dashboard.
        NavDashboard => "nav_dashboard",
        /// the menu's link to the history.
        NavHistory => "nav_history",
        /// a link of the menu, called by the three others.
        NavItem => "nav_item",
        /// the menu's links to the models.
        NavResources => "nav_resources",
        /// the title of a page, its buttons on the right.
        PageHeader => "page_header",
        /// how many rows a page shows.
        PageSize => "page_size",
        /// the previous / next arrows.
        Pager => "pager",
        /// the rank of an account.
        RankBadge => "rank_badge",
        /// gives an account another rank.
        RankForm => "rank_form",
        /// mails an account the link to choose a password.
        ResetPasswordForm => "reset_password_form",
        /// a box to tick, with its label.
        RightsBox => "rights_box",
        /// the way to the rights of an admin or a group.
        RightsLink => "rights_link",
        /// the tables of the rights grid, on a narrow screen.
        RightsMenu => "rights_menu",
        /// a column of the rights grid.
        RightsRow => "rights_row",
        /// the tables of the rights grid, on a wide screen.
        RightsToc => "rights_toc",
        /// the menu of a row of the list.
        RowMenu => "row_menu",
        /// the search of a list.
        SearchField => "search_field",
        /// checks every row of the page.
        SelectAll => "select_all",
        /// folds the side menu.
        SidebarToggle => "sidebar_toggle",
        /// back to the site.
        SiteLink => "site_link",
        /// a model on the dashboard, and how many rows it has.
        StatCard => "stat_card",
        /// a group waiting for a manager.
        TakenByBadge => "taken_by_badge",
        /// light or dark.
        ThemeToggle => "theme_toggle",
        /// picks who a group is handed to.
        TransferForm => "transfer_form",
        /// a right at stake in a transfer.
        TransferLine => "transfer_line",
        /// the value of a column.
        Value => "value",
    }
}

component_keys! {
    /// A block of the admin: its frame is replaced by `.with_component(…)`, the
    /// components in it by `.with_block(…)`.
    Block in "admin" / "block" {
        /// the side menu, whole.
        Navbar => "navbar",
        /// the links of the side menu.
        Nav => "nav",
        /// the right of the top bar.
        Topbar => "topbar",
        /// the title of a list and its buttons.
        ListHeader => "list_header",
        /// the search and the filters' button.
        ListSearch => "list_search",
        /// the bar of the checked rows.
        ListBulk => "list_bulk",
        /// the filters of a list.
        ListFilters => "list_filters",
        /// the rows of a list, under `list_toolbar`.
        ListTable => "list_table",
        /// above the rows: check them, sort them, how many.
        ListToolbar => "list_toolbar",
        /// the previous / next page of a list.
        ListPagination => "list_pagination",
        /// the title of a row's page, and its buttons.
        DetailHeader => "detail_header",
        /// the buttons of a row's page.
        DetailActions => "detail_actions",
        /// the columns of a row.
        DetailFields => "detail_fields",
        /// the groups of an account.
        DetailGroups => "detail_groups",
        /// the manager of a group.
        DetailTransfer => "detail_transfer",
        /// deleting the row, set apart.
        DetailDanger => "detail_danger",
        /// the create and the edit form. It needs `form_fields`.
        Form => "form",
        /// the account's own groups.
        DashboardGroups => "dashboard_groups",
        /// the models, one card each.
        DashboardResources => "dashboard_resources",
        /// what narrows the history.
        HistoryFilters => "history_filters",
        /// the entries of the history.
        HistoryTable => "history_table",
        /// what an entry changed.
        HistoryChanges => "history_changes",
        /// the form of the rights, a table after the other.
        RightsGrid => "rights_grid",
        /// a table of the rights grid.
        RightsTable => "rights_table",
        /// handing a group over.
        Transfer => "transfer",
        /// the sign-in page. It needs `login_form`.
        Login => "login",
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

/// The components kept closed: what the scripts and the security of every page
/// rest on.
const CLOSED: [Entry; 4] = [
    entry!("admin", "internal", "burger", None, None),
    entry!("admin", "internal", "icons", None, None),
    entry!("admin", "internal", "modal", None, None),
    entry!("admin", "internal", "stylesheets", None, None),
];

/// Every component of the theme.
pub(in crate::component) fn components() -> impl Iterator<Item = Entry> {
    Component::ALL
        .iter()
        .map(|key| key.component())
        .chain(CLOSED)
}

/// Every block of the theme.
pub(in crate::component) fn blocks() -> Vec<BlockEntry> {
    Block::ALL.iter().copied().map(BlockEntry::of).collect()
}

/// The implicit parameter `name`, when a page of the admin holds it. That every
/// page showing the component does is seen when they are tried at startup
/// ([`trial`](crate::admin::template::trial)).
pub(in crate::component) fn implicit(name: &str) -> Option<Implicit> {
    keys::held(name).map(|arg_type| Implicit { arg_type })
}
