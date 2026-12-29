//! `GET {admin}/`: the dashboard.
use std::sync::Arc;

use axum::response::IntoResponse;
use axum::{
    Extension,
    response::{Redirect, Response},
};

use super::routes::AdminState;
use crate::{
    admin::{
        builder::site::AdminSite,
        router::context::{Crumb, DashboardContext, ResourceCard, insert_page_fields, put_crumbs},
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::AppResult,
    auth::{
        permissions::rights::{Crud, CrudAction},
        user::current_user::CurrentUser,
    },
    http::request::Request,
    translation::t,
};

pub(super) async fn admin_dashboard_redirect(
    Extension(admin): Extension<Arc<AdminState>>,
) -> Response {
    Redirect::permanent(&admin.paths.dashboard).into_response()
}

pub(super) async fn admin_dashboard(
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(current_user): Extension<CurrentUser>,
    mut req: Request,
) -> AppResult<Response> {
    // One query for every count; a failure leaves the counts out, traced.
    let resource_counts = site
        .counts(&req.engine.db, &current_user)
        .await
        .inspect_err(|error| crate::log::admin::dashboard_counts_failed(error))
        .ok()
        .unwrap_or_default();

    let my_groups = my_groups(&current_user, &site);

    super::page_context::insert_shared_context(
        &mut req,
        &admin,
        &site,
        &current_user,
        "",
        Page::Dashboard,
    );
    insert_admin_messages(&mut req.context, "dashboard");
    put_crumbs(
        &mut req,
        &[Crumb::here(t(
            runique_i18n::keys::admin::base::label::DASHBOARD,
        ))],
    );
    let cards = super::page_context::nav_resources(&admin, &site, &current_user)
        .into_iter()
        .map(|resource| ResourceCard {
            count: resource_counts.get(&resource.key).copied(),
            key: resource.key,
            title: resource.title,
            list_url: resource.list_url,
        })
        .collect();
    insert_page_fields(
        &mut req,
        &DashboardContext {
            current_page: "dashboard",
            cards,
            my_groups,
        },
    )?;

    req.render(Page::Dashboard.template())
}

/// The account's own groups, as the dashboard shows them: each group's name,
/// whether it is a staff group, and what it lets the account do, table by
/// table. Read from the account already loaded (its effective rights, the
/// manager's ceiling applied), never from the framework's tables.
pub(crate) fn my_groups(
    user: &CurrentUser,
    site: &AdminSite,
) -> Vec<crate::admin::router::context::MyGroup> {
    use crate::admin::router::{
        context::{MyGroup, MyGroupRight},
        permission::grid::{right_text, table_right_label},
    };
    let label = |right: &str| right_text(table_right_label(right), right);
    user.groups
        .iter()
        .map(|group| {
            let rights: Vec<MyGroupRight> = group
                .permissions
                .iter()
                .filter_map(|p| {
                    let given = CrudAction::from(p);
                    let names: Vec<String> = Crud::ALL
                        .into_iter()
                        .filter(|right| given.has(*right))
                        .map(|right| label(right.name()))
                        .collect();
                    if names.is_empty() {
                        return None;
                    }
                    let table = site
                        .model(&p.resource_key)
                        .map_or_else(|| p.resource_key.clone(), |m| m.title());
                    Some(MyGroupRight {
                        table,
                        rights: names.join(", "),
                    })
                })
                .collect();
            MyGroup {
                name: group.name.clone(),
                staff: group.is_staff,
                rights,
            }
        })
        .collect()
}
