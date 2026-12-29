//! `POST {admin}/{resource}/{id}/groups`: the groups an account belongs to,
//! among those the viewer manages, then back to the account's page.
use std::sync::Arc;

use axum::{
    Extension,
    extract::Path,
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::DbErr;

use crate::{
    admin::{
        builder::{confirm_form::ConfirmForm, registered::AdminError, site::AdminSite},
        constants::form_names,
        router::{
            page_context::{failure, unknown_resource},
            routes::AdminState,
        },
    },
    aliases::AppResult,
    auth::{
        gate::{Refusal, account::membership::set_memberships, decision::refusal::RefusalReason},
        user::{self, current_user::CurrentUser},
    },
    forms::validation_form::ValidationForm,
    http::request::Request,
    schema::pk_type::Pk,
    translation::t,
};

/// The box of group `id` in the account's page.
pub(crate) fn group_box(id: i32) -> String {
    format!("g__{id}")
}

pub(crate) async fn memberships_view(
    Path((resource, id)): Path<(String, String)>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    let Ok(target) = id.parse::<Pk>() else {
        return failure(not_found(), &req, &admin).await;
    };
    if !model.is_account_table() {
        return failure(not_found(), &req, &admin).await;
    }
    let back = admin.paths.detail_of(&site, model.key(), &id);

    let form = req.form::<ConfirmForm<user::Entity>>(form_names::GROUPS);
    let message = match ValidationForm::try_form(form, &req).await {
        Err(_) => Err(t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned()),
        Ok(_) => match crate::admin::ticked_boxes::<i32, Vec<i32>>(&req, "g__") {
            None => Err(Refusal::new(RefusalReason::NoRight).message()),
            Some(groups) => set_memberships(&user, target, &groups, &req.engine.db)
                .await
                .map_err(|e| match e {
                    DbErr::Custom(message) => message,
                    other => {
                        tracing::error!(error = %other, "{}", crate::translation::t(runique_i18n::keys::admin::log::ACCOUNT_GROUPS_WRITE_FAILED));
                        Refusal::new(RefusalReason::WriteFailed).message()
                    }
                }),
        },
    };
    match message {
        Ok(()) => {
            req.notices
                .success(t(runique_i18n::keys::admin::edit::info::SUCCESS))
                .await
        }
        Err(message) => req.notices.error(message).await,
    }
    Ok(Redirect::to(&back).into_response())
}
