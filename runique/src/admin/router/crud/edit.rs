//! `GET/POST {admin}/{resource}/{id}/edit`: one row's form, written through the gate.
use axum::{
    extract::Path,
    response::{IntoResponse, Redirect},
};

use crate::{
    admin::{
        builder::registered::FormOutcome,
        error::AdminResult,
        router::{
            admin_env::AdminEnv,
            context::{Crumb, EditContext, FormTexts, ResourceRef},
        },
        template::Page,
    },
    http::request::Request,
    translation::t,
};

pub(crate) async fn edit_view(
    Path((resource, id)): Path<(String, String)>,
    env: AdminEnv,
    req: Request,
) -> AdminResult {
    let AdminEnv { site, admin, user } = &env;
    let model = env.model(&resource)?;
    let form = match model.edit(&req, user, &id).await {
        Ok(FormOutcome::Show(form)) => form,
        Ok(FormOutcome::Saved(_)) => {
            req.notices
                .success(t(runique_i18n::keys::admin::edit::info::SUCCESS))
                .await;
            let detail = admin.paths.detail_of(site, model.key(), &id);
            return Ok(Redirect::to(&detail).into_response());
        }
        Err(error) => return Err(error),
    };
    let key = model.key();
    let list_url = admin.paths.list_of(key);
    let cancel_url = admin.paths.detail_of(site, key, &id);

    let crumbs = [
        Crumb::link(model.title(), &list_url),
        Crumb::link(format!("#{id}"), &cancel_url),
        Crumb::here(t(runique_i18n::keys::admin::edit::label::BREADCRUMB)),
    ];
    env.render(
        req,
        Page::Edit,
        key,
        &crumbs,
        &EditContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "edit",
            list_url,
            texts: FormTexts {
                form_action: admin.paths.edit_of(key, &id),
                cancel_url,
                cancel_label: t(runique_i18n::keys::admin::edit::label::BTN_CANCEL).into_owned(),
                submit_label: t(runique_i18n::keys::admin::edit::label::BTN_SUBMIT).into_owned(),
                no_fields_label: t(runique_i18n::keys::admin::edit::label::NO_FIELDS).into_owned(),
            },
            object_id: id,
            form_fields: form,
        },
    )
}
