//! The context of each generated page, its fields given to the blocks and the
//! components of the page. A project's own component reads the page's too
//! (`@name`): renaming one is a breaking change, to follow in
//! `PAGE_KEYS` (`admin/template/keys.rs`).
//!
//! Every page also gets what surrounds it ([`Chrome`]), `current_user`, `lang`
//! and its translated texts (`admin_<page>_<key>`).
//!
//! Every link comes built: a page never assembles a URL from a route name
//! or the admin's prefix. A link the account may not follow is `None`, and
//! its button isn't shown; the gate decides again on the page it leads to.
mod chrome;
mod dashboard;
mod detail;
mod form;
mod history;
mod list;
mod login;
mod pager;
mod rights;
mod transfer;
pub use chrome::{Chrome, Crumb, NavLinks, NavResource, ResourceLinks, ResourceRef, RowLinks};
pub(crate) use chrome::{insert_page_fields, put_crumbs};
pub use dashboard::{DashboardContext, MyGroup, MyGroupRight, ResourceCard};
pub use detail::{DetailActions, DetailContext, DetailField, DetailSheet, Memberships, RankForm};
pub use form::{CreateContext, EditContext, FormTexts};
pub use history::{
    HistoryChange, HistoryContext, HistoryEntryContext, HistoryFilters, HistoryLinks,
    HistoryResource, HistoryRow,
};
pub use list::{
    BulkBar, FilterGroup, FilterOption, FilterPanel, ListColumn, ListContext, ListEntry,
    ListSearch, SortLink,
};
pub use login::{LoginContext, LoginForm};
pub use pager::Pager;
pub(crate) use pager::clear_filter_query;
pub use rights::{GridBox, GridColumn, GridTable, GroupSelect, RightsContext};
pub use transfer::{TransferChoice, TransferContext, TransferLine};

#[cfg(test)]
#[path = "tests/context.rs"]
mod tests;
