//! What every admin page shows around its content, and the page of a failure.
use axum::response::{IntoResponse, Redirect, Response};

use super::{
    AdminState,
    context::{Chrome, NavLinks, NavResource},
};
use crate::{
    admin::{
        AdminConfig,
        builder::{registered::AdminError, site::AdminSite},
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::AppResult,
    auth::user::current_user::CurrentUser,
    errors::{AppError, ErrorContext},
    http::Request,
    translation::{current_lang, t},
};

/// What the gate or the database said no with: a refusal as a flash message
/// and a redirect to the dashboard, a database failure as an error page.
pub(super) async fn failure(
    error: AdminError,
    req: &Request,
    admin: &AdminState,
) -> AppResult<Response> {
    match error {
        AdminError::Refused(refusal) => {
            req.notices.error(refusal.message()).await;
            Ok(Redirect::to(&admin.paths.dashboard).into_response())
        }
        AdminError::Db(error) => Err(Box::new(AppError::new(ErrorContext::database(error)))),
    }
}

/// The models of the menu, `user`'s rights applied.
pub(super) fn nav_resources(
    admin: &AdminState,
    site: &AdminSite,
    user: &CurrentUser,
) -> Vec<NavResource> {
    site.navigation(user, &admin.config.resource_order)
        .into_iter()
        .map(|entry| NavResource {
            list_url: admin.paths.list_of(entry.key),
            key: entry.key.to_string(),
            title: entry.title,
        })
        .collect()
}

/// The site's name in the admin: the one the project set, else the admin's own.
pub(crate) fn site_title(config: &AdminConfig) -> String {
    if config.site_title.is_empty() {
        t(runique_i18n::keys::admin::base::label::TITLE).into_owned()
    } else {
        config.site_title.clone()
    }
}

/// The context every admin page shares: messages, prefix, site identity, the
/// signed-in user and the navigation, built here with the rights applied. The
/// page then replaces `current_page` and `crumbs` with its own.
pub(super) fn insert_shared_context(
    req: &mut Request,
    admin: &AdminState,
    site: &AdminSite,
    user: &CurrentUser,
    current_resource: &str,
    page: Page,
) {
    insert_admin_messages(&mut req.context, "base");
    req.context
        .insert("stylesheets", admin.sheets.of(page, current_resource));
    req.context.insert("current_user", user);
    let paths = &admin.paths;
    Chrome {
        admin_prefix: admin.config.prefix.trim_end_matches('/').to_string(),
        site_title: site_title(&admin.config),
        nav: NavLinks {
            dashboard: paths.dashboard.clone(),
            // Only when there is a history this account may read.
            history: (!site.history_scopes(&req.engine.db, user).is_empty())
                .then(|| paths.history.clone()),
            logout: paths.logout.clone(),
            site: admin.config.view_site_href().to_string(),
        },
        resources: nav_resources(admin, site, user),
        current_resource: current_resource.to_string(),
        current_page: "",
        crumbs: Vec::new(),
    }
    .insert_into(&mut req.context);
    req.context.insert("lang", current_lang().code());
}

/// What a page declared `admin` in `urlpatterns!` needs to extend
/// `admin_base.html`: stylesheets, menu with the rights applied, top bar and site
/// identity. `page` picks the stylesheets to load, `current_resource` the model
/// the menu highlights. It only prepares the display: what the handler reads or
/// writes still goes through the gate. Without a signed-in user, it adds nothing.
/// Asynchronous, though nothing in it waits yet: what the layout shows may one
/// day be read from the database.
pub async fn admin_page_context(
    req: &mut Request,
    admin: &AdminState,
    site: &AdminSite,
    page: Page,
    current_resource: &str,
) {
    let Some(user) = req.user.clone() else {
        return;
    };
    insert_shared_context(req, admin, site, &user, current_resource, page);
}

/// A resource key that matches no registered model.
pub(super) fn unknown_resource(resource: &str) -> AppResult<Response> {
    Err(Box::new(AppError::new(ErrorContext::not_found(resource))))
}
