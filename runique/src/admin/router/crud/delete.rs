//! `POST {admin}/{resource}/{id}/delete`: the delete through the gate,
//! confirmed beforehand in the page's modal; there is no page of its own.
use std::sync::Arc;

use axum::{
    Extension,
    extract::Path,
    response::{IntoResponse, Redirect, Response},
};

use crate::{
    admin::{
        builder::{registered::FormOutcome, site::AdminSite},
        router::{
            page_context::{failure, unknown_resource},
            routes::AdminState,
        },
    },
    aliases::AppResult,
    auth::user::current_user::CurrentUser,
    http::request::Request,
    translation::t,
};

/// Deletes row `id`, then goes back to the list: with the success, or with
/// why the delete didn't go through (its form's errors, else the token).
pub(crate) async fn delete_view(
    Path((resource, id)): Path<(String, String)>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    let list = admin.paths.list_of(model.key());
    match model.delete(&req, &user, &id).await {
        Ok(FormOutcome::Saved(_)) => {
            req.notices
                .success(t(runique_i18n::keys::admin::delete::info::SUCCESS))
                .await;
        }
        Ok(FormOutcome::Show(form)) => {
            let refused: Vec<&str> = form
                .get("errors")
                .and_then(|errors| errors.as_object())
                .into_iter()
                .flat_map(|errors| errors.values())
                .filter_map(|message| message.as_str())
                .collect();
            let message = if refused.is_empty() {
                t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned()
            } else {
                refused.join(" ")
            };
            req.notices.error(message).await;
        }
        Err(error) => return failure(error, &req, &admin).await,
    }
    Ok(Redirect::to(&list).into_response())
}
