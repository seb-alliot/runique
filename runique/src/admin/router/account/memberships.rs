//! `POST {admin}/{resource}/{id}/groups`: the groups an account belongs to,
//! among those the viewer manages, then back to the account's page.
use axum::extract::Path;

use crate::{
    admin::{
        builder::confirm_form::ConfirmForm,
        constants::form_names,
        error::AdminResult,
        router::admin_env::{AdminEnv, back_with_outcome},
    },
    auth::{
        gate::{Refusal, account::membership::set_memberships, decision::refusal::RefusalReason},
        user,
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
    env: AdminEnv,
    req: Request,
) -> AdminResult {
    let AdminEnv { site, admin, user } = &env;
    let model = env.model(&resource)?;
    let Ok(target) = id.parse::<Pk>() else {
        return Err(RefusalReason::NotFound.into());
    };
    if !model.is_account_table() {
        return Err(RefusalReason::NotFound.into());
    }
    let back = admin.paths.detail_of(site, model.key(), &id);

    let form = req.form::<ConfirmForm<user::Entity>>(form_names::GROUPS);
    let saved = match ValidationForm::try_form(form, &req).await {
        Err(_) => {
            Err(t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned())
        }
        Ok(_) => match crate::admin::ticked_boxes::<i32, Vec<i32>>(&req, "g__") {
            None => Err(Refusal::new(RefusalReason::NoRight).message()),
            Some(groups) => set_memberships(user, target, &groups, &req.engine.db)
                .await
                .map_err(|error| {
                    error.sentence(|e| crate::log::admin::account_groups_write_failed(e))
                }),
        },
    };
    Ok(back_with_outcome(&req, saved, &back).await)
}
