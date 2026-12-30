//! The routes of the model pages.
use std::sync::Arc;

use axum::{Extension, Router, middleware, routing::get};

use super::{AdminPaths, account, crud, history, permission};
use crate::{
    admin::{builder::site::AdminSite, constants::route_names, error::refused_to_dashboard},
    urlpatterns,
};

/// The model pages, served at `paths`, sharing `site`. Still named in
/// `urlpatterns!`, for a project's own templates (`{% link "admin_list" … %}`).
pub(crate) fn refonte_router(paths: &AdminPaths, site: Arc<AdminSite>) -> Router {
    urlpatterns! {
        &paths.list => get(crud::list::list_view), name = route_names::LIST,
        &paths.detail => get(crud::detail::detail_view), name = route_names::DETAIL,
        &paths.create => get(crud::create::create_view).post(crud::create::create_view), name = route_names::CREATE,
        &paths.rights => get(permission::rights::rights_view).post(permission::rights::rights_view), name = route_names::RIGHTS,
        &paths.rank => axum::routing::post(permission::rank::rank_view), name = route_names::RANK,
        &paths.group_select => get(permission::rights::group_select_view), name = route_names::GROUP_SELECT,
        &paths.groups => axum::routing::post(account::memberships::memberships_view), name = route_names::GROUPS,
        &paths.transfer => get(permission::transfer::transfer_view).post(permission::transfer::transfer_view), name = route_names::TRANSFER,
        &paths.bulk => axum::routing::post(crud::bulk::bulk_view), name = route_names::BULK,
        &paths.reset_password => axum::routing::post(account::reset_password::reset_password_view), name = route_names::RESET_PASSWORD,
        &paths.history => get(history::history_view), name = route_names::HISTORY,
        &paths.history_entry => get(history::history_entry_view), name = route_names::HISTORY_ENTRY,
        &paths.delete => axum::routing::post(crud::delete::delete_view), name = route_names::DELETE,
        &paths.edit => get(crud::edit::edit_view).post(crud::edit::edit_view), name = route_names::EDIT,
    }
    .into_router()
    .route_layer(middleware::from_fn(refused_to_dashboard))
    .layer(Extension(site))
}

#[cfg(test)]
#[path = "tests/model_routes.rs"]
mod tests;
