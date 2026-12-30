//! `GET/POST {admin}/users/{id}/rights`: the grid of an admin's own rights,
//! ticked by a director or the superuser, table by table, column by column.
use axum::{
    extract::{Path, Query},
    response::{IntoResponse, Redirect},
};
use sea_orm::EntityTrait;

use super::grid::{GridScope, grid, sent_grid};
use crate::{
    admin::{
        builder::{confirm_form::ConfirmForm, site::AdminSite},
        constants::form_names,
        error::{AdminError, AdminResult},
        router::{
            admin_env::{AdminEnv, back_with_outcome},
            context::{Crumb, GroupSelect, ResourceRef, RightsContext},
        },
        template::Page,
    },
    aliases::{ADb, StrMap},
    auth::{
        constants::resource_key::GROUPS,
        gate::{
            Refusal,
            account::{
                membership::managed_groups,
                rights_grid::{may_set, may_set_group, set_admin_rights, set_group_rights},
            },
            decision::refusal::RefusalReason,
        },
        permissions::{
            Permission, RightsOwner,
            group::{self, Model},
            rank::Rank,
        },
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
    scope: GridScope,
) -> Result<Vec<Permission>, String> {
    if !confirmed {
        return Err(t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned());
    }
    sent_grid(site, req, scope).ok_or_else(|| Refusal::new(RefusalReason::NoRight).message())
}

pub(crate) async fn rights_view(
    Path((resource, id)): Path<(String, String)>,
    env: AdminEnv,
    req: Request,
) -> AdminResult {
    let AdminEnv { site, admin, user } = &env;
    let model = env.model(&resource)?;
    if model.key() == GROUPS {
        return group_rights(id, &env, req).await;
    }
    if !model.is_account_table() {
        return Err(RefusalReason::NotFound.into());
    }
    let target: Pk = id.parse().map_err(|_| RefusalReason::NotFound)?;
    let account = BuiltinUserEntity::lookup_by_id(&req.engine.db, copy_pk(&target))
        .await?
        .ok_or(RefusalReason::NotFound)?;
    may_set(user, &account)?;
    let key = model.key();
    let back = admin.paths.detail_of(site, key, &id);

    let form = req.form::<ConfirmForm<user::Entity>>(form_names::RIGHTS);
    if !req.method.is_safe() {
        let confirmed = ValidationForm::try_form(form, &req).await.is_ok();
        let saved = match posted_grid(confirmed, site, &req, GridScope::Admin) {
            Err(message) => Err(message),
            Ok(grants) => set_admin_rights(user, target, &grants, &req.engine.db)
                .await
                .map_err(|error| {
                    error.sentence(|e| crate::log::admin::account_rights_write_failed(e))
                }),
        };
        return Ok(back_with_outcome(&req, saved, &back).await);
    }

    let held = RightsOwner::Account(target).grid(&req.engine.db).await?;
    let form_fields = serde_json::to_value(form.forms()).unwrap_or_default();
    let list_url = admin.paths.list_of(key);
    let crumbs = rights_crumbs(&model.title(), &list_url, &account.username, &back);
    env.render(
        req,
        Page::Rights,
        key,
        &crumbs,
        &RightsContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "rights",
            list_url,
            form_action: admin.paths.rights_of(key, &id),
            object_id: id,
            account_name: account.username,
            tables: grid(site, &held, GridScope::Admin),
            is_group: false,
            group_select: None,
            form_fields,
            cancel_url: back,
        },
    )
}

/// A group's rights: what its members may do on the developer's tables.
/// Same page as an admin's grid, written by `set_group_rights`.
pub(super) async fn group_rights(id: String, env: &AdminEnv, req: Request) -> AdminResult {
    let AdminEnv { site, admin, user } = env;
    let group_id: i32 = id.parse().map_err(|_| RefusalReason::NotFound)?;
    let group = group_to_set(user, group_id, &req.engine.db).await?;
    let key = GROUPS;
    let back = admin.paths.detail_of(site, key, &id);
    let scope = GridScope::Group {
        giver: (user.rank == Rank::Admin).then_some(user.rights.as_slice()),
    };

    let form = req.form::<ConfirmForm<group::Entity>>(form_names::RIGHTS);
    if !req.method.is_safe() {
        let confirmed = ValidationForm::try_form(form, &req).await.is_ok();
        let saved = match posted_grid(confirmed, site, &req, scope) {
            Err(message) => Err(message),
            Ok(grants) => set_group_rights(user, group_id, &grants, &req.engine.db)
                .await
                .map_err(|error| {
                    error.sentence(|e| crate::log::admin::group_rights_write_failed(e))
                }),
        };
        return Ok(back_with_outcome(&req, saved, &back).await);
    }

    let held = RightsOwner::Group(group_id).grid(&req.engine.db).await?;
    let title = site.model(key).map(|m| m.title()).unwrap_or_default();
    let group_choices: Vec<(String, String)> = managed_groups(user, &req.engine.db)
        .await?
        .into_iter()
        .map(|g| (g.id.to_string(), g.name))
        .collect();
    let form_fields = serde_json::to_value(form.forms()).unwrap_or_default();
    let list_url = admin.paths.list_of(key);
    let crumbs = rights_crumbs(&title, &list_url, &group.name, &back);
    let group_select = GroupSelect {
        action: admin.paths.group_select.clone(),
        choices: group_choices,
        current: id.clone(),
        sheet_url: back.clone(),
    };
    env.render(
        req,
        Page::Rights,
        key,
        &crumbs,
        &RightsContext {
            resource: ResourceRef::new(key, title),
            resource_key: key,
            current_page: "rights",
            list_url,
            form_action: admin.paths.rights_of(key, &id),
            object_id: id,
            account_name: group.name,
            tables: grid(site, &held, scope),
            is_group: true,
            group_select: Some(group_select),
            form_fields,
            cancel_url: back,
        },
    )
}

/// The group `id`, when `user` may set its rights. One he may not set is
/// refused like a missing one.
async fn group_to_set(user: &CurrentUser, id: i32, db: &ADb) -> Result<Model, AdminError> {
    let group = group::Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or(RefusalReason::NotFound)?;
    may_set_group(user, &group)?;
    Ok(group)
}

/// `GET {admin}/groups/rights?group={id}`: the group picked in the rights
/// page's selector. Changes nothing: it sends to that group's grid, which the
/// gate checks again; a group the account may not set is refused like a
/// missing one, so its existence tells nothing.
pub(crate) async fn group_select_view(
    Query(params): Query<StrMap>,
    env: AdminEnv,
    req: Request,
) -> AdminResult {
    let AdminEnv { admin, user, .. } = &env;
    // Without a group, the first one the account may set, by name: the
    // list's "rights" shortcut.
    let group_id = match params.get("group") {
        Some(id) => id.parse().ok(),
        None => managed_groups(user, &req.engine.db)
            .await?
            .first()
            .map(|group| group.id),
    };
    let group_id: i32 = group_id.ok_or(RefusalReason::NotFound)?;
    group_to_set(user, group_id, &req.engine.db).await?;
    let url = admin.paths.rights_of(GROUPS, &group_id.to_string());
    Ok(Redirect::to(&url).into_response())
}
