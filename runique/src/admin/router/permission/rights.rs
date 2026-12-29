//! `GET/POST {admin}/users/{id}/rights`: the grid of an admin's own rights,
//! ticked by a dirigeant or the superuser, table by table, column by column.
use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, Query},
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter};

use super::grid::{grid, sent_grid, within_holder};
use crate::{
    admin::{
        builder::{confirm_form::ConfirmForm, registered::AdminError, site::AdminSite},
        constants::form_names,
        router::{
            context::{Crumb, GroupSelect, ResourceRef, RightsContext, put, put_crumbs},
            page_context::{chrome, failure, unknown_resource},
            routes::AdminState,
        },
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::{ADb, AppResult, StrMap},
    auth::{
        constants::resource_key::GROUPES,
        gate::{
            Refusal,
            account::rights_grid::{TableGrant, may_set, set_admin_rights},
            decision::refusal::RefusalReason,
        },
        permissions::{group::Model, group_rights, rank::Rang},
        user::{self, BuiltinUserEntity, current_user::CurrentUser},
    },
    forms::{traits::runique_form::FormAccess, validation_form::ValidationForm},
    http::request::Request,
    schema::pk_type::{Pk, copy_pk},
    translation::t,
};

/// The path to a rights page: the list, the account or the group, the rights.
fn rights_crumbs(model: &str, list_url: &str, name: &str, sheet_url: &str) -> [Crumb; 3] {
    [
        Crumb::link(model, list_url),
        Crumb::link(name, sheet_url),
        Crumb::here(t(runique_i18n::keys::admin::rights::label::TITLE)),
    ]
}

/// The grid a page sends, or the message that refuses it: a form that isn't
/// `confirmed`, a box the page doesn't have.
fn posted_grid(
    confirmed: bool,
    site: &AdminSite,
    req: &Request,
    for_group: bool,
) -> Result<Vec<TableGrant>, String> {
    if !confirmed {
        return Err(t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned());
    }
    sent_grid(site, req, for_group).ok_or_else(|| Refusal::new(RefusalReason::NoRight).message())
}

/// The message of a grid that wasn't written: the gate's own, else a general
/// one, the database's text going to the log under `log_key`.
fn write_refusal(error: DbErr, log_key: &str) -> String {
    match error {
        DbErr::Custom(message) => message,
        other => {
            tracing::error!(error = %other, "{}", t(log_key));
            Refusal::new(RefusalReason::WriteFailed).message()
        }
    }
}

/// Back to the page of the account or the group, with what became of the grid.
async fn back_to_the_sheet(req: &Request, saved: Result<(), String>, sheet: &str) -> Response {
    match saved {
        Ok(()) => {
            req.notices
                .success(t(runique_i18n::keys::admin::edit::info::SUCCESS))
                .await
        }
        Err(message) => req.notices.error(message).await,
    }
    Redirect::to(sheet).into_response()
}

pub(crate) async fn rights_view(
    Path((resource, id)): Path<(String, String)>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    mut req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    if model.key() == GROUPES {
        return group_rights(id, site, admin, user, req).await;
    }
    if !model.is_account_table() {
        return failure(not_found(), &req, &admin).await;
    }
    let Ok(target) = id.parse::<Pk>() else {
        return failure(not_found(), &req, &admin).await;
    };
    let Some(account) = BuiltinUserEntity::find_by_id(&req.engine.db, copy_pk(&target)).await
    else {
        return failure(not_found(), &req, &admin).await;
    };
    if may_set(&user, &account).is_err() {
        return failure(not_found(), &req, &admin).await;
    }
    let key = model.key();
    let back = admin.paths.detail_of(&site, key, &id);

    let form = req.form::<ConfirmForm<user::Entity>>(form_names::RIGHTS);
    if !req.method.is_safe() {
        let confirmed = ValidationForm::try_form(form, &req).await.is_ok();
        let saved = match posted_grid(confirmed, &site, &req, false) {
            Err(message) => Err(message),
            Ok(grants) => set_admin_rights(&user, target, &grants, &req.engine.db)
                .await
                .map_err(|error| {
                    write_refusal(
                        error,
                        runique_i18n::keys::admin::log::ADMIN_RIGHTS_GRID_WRITE_FAILED,
                    )
                }),
        };
        return Ok(back_to_the_sheet(&req, saved, &back).await);
    }

    let rows = match group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(target))
        .all(&req.engine.db)
        .await
    {
        Ok(rows) => rows,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let form_fields = serde_json::to_value(form.forms()).unwrap_or_default();
    chrome(&mut req, &admin, &site, &user, key, Page::Rights);
    insert_admin_messages(&mut req.context, "rights");
    let list_url = admin.paths.list_of(key);
    put_crumbs(
        &mut req,
        &rights_crumbs(&model.title(), &list_url, &account.username, &back),
    );
    put(
        &mut req,
        &RightsContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "rights",
            list_url,
            form_action: admin.paths.rights_of(key, &id),
            object_id: id,
            account_name: account.username,
            tables: grid(&site, &rows, false),
            is_group: false,
            group_select: None,
            form_fields,
            cancel_url: back,
        },
    )?;
    req.render(Page::Rights.template())
}

/// A group's rights: what its members may do on the developer's tables.
/// Same page as an admin's grid, written by `set_group_rights`.
pub(super) async fn group_rights(
    id: String,
    site: Arc<AdminSite>,
    admin: Arc<AdminState>,
    user: CurrentUser,
    mut req: Request,
) -> AppResult<Response> {
    use crate::auth::{
        gate::account::rights_grid::{may_set_group, set_group_rights},
        permissions::group,
    };
    let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    let Ok(group_id) = id.parse::<i32>() else {
        return failure(not_found(), &req, &admin).await;
    };
    let group = match group::Entity::find_by_id(group_id)
        .one(&req.engine.db)
        .await
    {
        Ok(Some(group)) => group,
        Ok(None) => return failure(not_found(), &req, &admin).await,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    if may_set_group(&user, &group).is_err() {
        return failure(not_found(), &req, &admin).await;
    }
    let key = GROUPES;
    let back = admin.paths.detail_of(&site, key, &id);

    let form = req.form::<ConfirmForm<group::Entity>>(form_names::RIGHTS);
    if !req.method.is_safe() {
        let confirmed = ValidationForm::try_form(form, &req).await.is_ok();
        let saved = match posted_grid(confirmed, &site, &req, true) {
            Err(message) => Err(message),
            Ok(grants) => set_group_rights(&user, group_id, &grants, &req.engine.db)
                .await
                .map_err(|error| {
                    write_refusal(
                        error,
                        runique_i18n::keys::admin::log::GROUP_RIGHTS_GRID_WRITE_FAILED,
                    )
                }),
        };
        return Ok(back_to_the_sheet(&req, saved, &back).await);
    }

    let rows = match group_rights::Entity::find()
        .filter(group_rights::Column::GroupeId.eq(group_id))
        .all(&req.engine.db)
        .await
    {
        Ok(rows) => rows,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let title = site.model(key).map(|m| m.title()).unwrap_or_default();
    // An admin is offered only what he may give: neither a table nor a
    // column he holds no right on shows, not even by its name.
    let mut tables = grid(&site, &rows, true);
    if user.rang == Rang::Admin {
        tables = within_holder(tables, &user.droits);
    }
    let group_choices: Vec<(String, String)> = match managed_groups(&user, &req.engine.db).await {
        Ok(groups) => groups
            .into_iter()
            .map(|g| (g.id.to_string(), g.nom))
            .collect(),
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let form_fields = serde_json::to_value(form.forms()).unwrap_or_default();
    chrome(&mut req, &admin, &site, &user, key, Page::Rights);
    insert_admin_messages(&mut req.context, "rights");
    let list_url = admin.paths.list_of(key);
    put_crumbs(
        &mut req,
        &rights_crumbs(&title, &list_url, &group.nom, &back),
    );
    let group_select = GroupSelect {
        action: admin.paths.group_select.clone(),
        choices: group_choices,
        current: id.clone(),
        sheet_url: back.clone(),
    };
    put(
        &mut req,
        &RightsContext {
            resource: ResourceRef::new(key, title),
            resource_key: key,
            current_page: "rights",
            list_url,
            form_action: admin.paths.rights_of(key, &id),
            object_id: id,
            account_name: group.nom,
            tables,
            is_group: true,
            group_select: Some(group_select),
            form_fields,
            cancel_url: back,
        },
    )?;
    req.render(Page::Rights.template())
}

/// The groups `user` may set, by name (see the gate's `managed_groups`).
pub(crate) async fn managed_groups(user: &CurrentUser, db: &ADb) -> Result<Vec<Model>, DbErr> {
    crate::auth::gate::account::membership::managed_groups(user, db).await
}

/// `GET {admin}/groupes/rights?groupe={id}`: the group picked in the rights
/// page's selector. Changes nothing: it sends to that group's grid, which the
/// gate checks again; a group the account may not set is refused like a
/// missing one, so its existence tells nothing.
pub(crate) async fn group_select_view(
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    Query(params): Query<StrMap>,
    req: Request,
) -> AppResult<Response> {
    use crate::auth::{gate::account::rights_grid::may_set_group, permissions::group};
    let not_found = || AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    // Without a group, the first one the account may set, by name: the
    // list's "rights" shortcut.
    let group_id = match params.get("groupe") {
        Some(id) => match id.parse::<i32>() {
            Ok(id) => id,
            Err(_) => return failure(not_found(), &req, &admin).await,
        },
        None => match managed_groups(&user, &req.engine.db).await {
            Ok(groups) => match groups.first() {
                Some(group) => group.id,
                None => return failure(not_found(), &req, &admin).await,
            },
            Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
        },
    };
    let group = match group::Entity::find_by_id(group_id)
        .one(&req.engine.db)
        .await
    {
        Ok(Some(group)) => group,
        Ok(None) => return failure(not_found(), &req, &admin).await,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    if may_set_group(&user, &group).is_err() {
        return failure(not_found(), &req, &admin).await;
    }
    let url = admin.paths.rights_of(GROUPES, &group_id.to_string());
    Ok(Redirect::to(&url).into_response())
}
