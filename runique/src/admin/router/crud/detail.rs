//! `GET {admin}/{resource}/{id}/detail`: one row of a model.
use std::sync::Arc;

use axum::{Extension, extract::Path, response::Response};
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter};
use serde_json::Value;

use crate::{
    admin::{
        builder::{
            registered::{AdminError, RegisteredModel},
            site::AdminSite,
        },
        router::{
            AdminView,
            account::{
                memberships::group_box,
                summary::{AccountSummary, account_summaries, rank_key},
            },
            context::{
                Crumb, DetailActions, DetailContext, DetailField, DetailSheet, GridBox,
                Memberships, RankForm, ResourceRef, TransferChoice, insert_page_fields, put_crumbs,
            },
            page_context::{failure, insert_shared_context, unknown_resource},
            path::AdminPaths,
            permission::rank::rank_choices,
            routes::AdminState,
        },
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::{ADb, AppResult},
    auth::{
        constants::resource_key::GROUPS,
        gate::account::{
            group_transfer,
            membership::{managed_groups, may_set_memberships},
            rights_grid::{may_set, may_set_group},
        },
        permissions::{group::Entity, rank::Rank, user_groups},
        user::{BuiltinUserEntity, current_user::CurrentUser},
    },
    http::request::Request,
    schema::pk_type::{Pk, copy_pk},
    translation::t,
};

/// `order` cut to the columns the row holds: a column the account can't read
/// isn't in it. A template's map loses its keys' order, hence the separate list.
pub(crate) fn readable_in_order(order: Vec<&'static str>, entry: &Value) -> Vec<&'static str> {
    order
        .into_iter()
        .filter(|column| entry.get(column).is_some())
        .collect()
}

/// The columns whose value never reaches the page's sheet.
const SECRET_COLUMNS: [&str; 2] = ["password", "password_hash"];

/// The row's `columns` as the page shows them, the key aside: it has its own line.
pub(crate) fn detail_fields(
    model: &dyn RegisteredModel,
    entry: &Value,
    columns: &[&'static str],
) -> Vec<DetailField> {
    let rich_columns = model.rich_columns();
    columns
        .iter()
        .filter(|column| **column != "id")
        .map(|column| {
            let secret = SECRET_COLUMNS.contains(column);
            DetailField {
                key: column,
                label: model.column_label(column),
                value: entry
                    .get(*column)
                    .filter(|_| !secret)
                    .cloned()
                    .unwrap_or_default(),
                rich: rich_columns.iter().any(|rich| rich == column),
                secret,
            }
        })
        .collect()
}

pub(crate) async fn detail_view(
    Path((resource, id)): Path<(String, String)>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    mut req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    if site.overridden_path(&resource, AdminView::Detail).is_some() {
        return unknown_resource(&resource);
    }
    let entry = match model.detail(&req.engine.db, &user, &id).await {
        Ok(entry) => entry,
        Err(error) => return failure(error, &req, &admin).await,
    };
    let detail_columns = readable_in_order(model.detail_order(), &entry);
    let key = model.key();
    let rights = model.rights(&user);
    let paths = &admin.paths;
    let account = match account_part(model, &user, &id, paths, &req.engine.db).await {
        Ok(part) => part,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let group = match group_part(key, &user, &id, paths, &req.engine.db).await {
        Ok(part) => part,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };

    insert_shared_context(&mut req, &admin, &site, &user, key, Page::Detail);
    insert_admin_messages(&mut req.context, "detail");
    insert_admin_messages(&mut req.context, "list");
    let list_url = paths.list_of(key);
    let breadcrumb = t(runique_i18n::keys::admin::detail::label::BREADCRUMB);
    put_crumbs(
        &mut req,
        &[
            Crumb::link(model.title(), &list_url),
            Crumb::here(format!("{breadcrumb} #{id}")),
        ],
    );
    let actions = DetailActions {
        list_url,
        edit: (rights.can_update || rights.can_update_own).then(|| paths.edit_of(key, &id)),
        reset_password: (model.is_account_table() && rights.can_update)
            .then(|| paths.reset_password_of(key, &id)),
        rights: account.rights_url.or(group.rights_url),
        rank: account.rank,
    };
    let sheet = DetailSheet {
        object_id: id.clone(),
        fields: detail_fields(model, &entry, &detail_columns),
        account: account.summary,
    };
    insert_page_fields(
        &mut req,
        &DetailContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "detail",
            actions,
            sheet,
            memberships: account.memberships,
            transfer: group.transfer,
            delete_url: (rights.can_delete || rights.can_delete_own)
                .then(|| paths.delete_of(key, &id)),
            object_id: id,
        },
    )?;
    req.render(Page::Detail.template())
}

/// What the page of an account adds to its row. Empty on another model's.
#[derive(Default)]
struct AccountPart {
    summary: Option<AccountSummary>,
    memberships: Option<Memberships>,
    rights_url: Option<String>,
    /// The rank of an account below the viewer's, offered to change.
    rank: Option<RankForm>,
}

async fn account_part(
    model: &dyn RegisteredModel,
    user: &CurrentUser,
    id: &str,
    paths: &AdminPaths,
    db: &ADb,
) -> Result<AccountPart, DbErr> {
    if !model.is_account_table() {
        return Ok(AccountPart::default());
    }
    let Ok(pk) = id.parse::<Pk>() else {
        return Ok(AccountPart::default());
    };
    let Some(account) = BuiltinUserEntity::find_by_id(db, copy_pk(&pk)).await else {
        return Ok(AccountPart::default());
    };

    let key = model.key();
    let rank = Rank::from(&account);
    let summary = account_summaries(db, std::slice::from_ref(&pk))
        .await?
        .remove(&pk);
    let groups = if may_set_memberships(user, &account) {
        managed_group_boxes(user, &account.id, db).await?
    } else {
        Vec::new()
    };
    let ranks = if rank < user.rank && account.id != user.id {
        rank_choices(user.rank)
    } else {
        Vec::new()
    };
    Ok(AccountPart {
        summary,
        memberships: (!groups.is_empty()).then(|| Memberships {
            action: paths.groups_of(key, id),
            groups,
        }),
        rights_url: may_set(user, &account)
            .is_ok()
            .then(|| paths.rights_of(key, id)),
        rank: (!ranks.is_empty()).then(|| RankForm {
            action: paths.rank_of(key),
            object_id: id.to_string(),
            choices: ranks,
            current: Some(rank_key(rank)),
        }),
    })
}

/// The groups the viewer manages, ticked when the account belongs.
async fn managed_group_boxes(
    user: &CurrentUser,
    account_id: &Pk,
    db: &ADb,
) -> Result<Vec<(String, GridBox)>, DbErr> {
    let managed = managed_groups(user, db).await?;
    let member_of: Vec<i32> = user_groups::Entity::find()
        .filter(user_groups::Column::UserId.eq(copy_pk(account_id)))
        .all(db)
        .await?
        .into_iter()
        .map(|membership| membership.group_id)
        .collect();
    Ok(managed
        .into_iter()
        .map(|group| {
            let ticked = GridBox {
                name: group_box(group.id),
                ticked: member_of.contains(&group.id),
            };
            (group.name, ticked)
        })
        .collect())
}

/// What the page of a group adds to its row: its rights grid for whoever may
/// set it, its transfer for a director, and who took it back if it waits for
/// a manager. Empty on another model's.
#[derive(Default)]
struct GroupPart {
    rights_url: Option<String>,
    transfer: Option<TransferChoice>,
}

async fn group_part(
    key: &str,
    user: &CurrentUser,
    id: &str,
    paths: &AdminPaths,
    db: &ADb,
) -> Result<GroupPart, DbErr> {
    if key != GROUPS {
        return Ok(GroupPart::default());
    }
    let Ok(group_id) = id.parse::<i32>() else {
        return Ok(GroupPart::default());
    };
    let Ok(Some(group)) = Entity::find_by_id(group_id).one(db).await else {
        return Ok(GroupPart::default());
    };

    let taken_by = group_transfer::taken_by(&[group_id], db)
        .await?
        .remove(&group_id);
    let receivers: Vec<(String, String)> = if user.rank >= Rank::Director {
        group_transfer::receivers(&group, db)
            .await?
            .into_iter()
            .map(|(id, name)| (id.to_string(), name))
            .collect()
    } else {
        Vec::new()
    };
    let action = (!receivers.is_empty()).then(|| paths.transfer_of(key, id));
    Ok(GroupPart {
        rights_url: may_set_group(user, &group)
            .is_ok()
            .then(|| paths.rights_of(key, id)),
        transfer: (taken_by.is_some() || action.is_some()).then_some(TransferChoice {
            taken_by,
            action,
            receivers,
        }),
    })
}

#[cfg(test)]
#[path = "tests/detail.rs"]
mod tests;
