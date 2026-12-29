//! `GET {admin}/{resource}/{id}/detail`: one row of a model.
use std::sync::Arc;

use axum::{Extension, extract::Path, response::Response};
use sea_orm::DbErr;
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
                summary::{account_summaries, rank_key},
            },
            context::{
                Crumb, DetailActions, DetailContext, DetailField, DetailSheet, GridBox,
                Memberships, RankForm, ResourceRef, TransferChoice, put, put_crumbs,
            },
            page_context::{chrome, failure, unknown_resource},
            routes::AdminState,
        },
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::AppResult,
    auth::{
        constants::resource_key::GROUPES,
        gate::account::{
            membership::{managed_groups, may_set_memberships},
            rights_grid::{may_set, may_set_group},
        },
        permissions::{group::Entity, rank::Rang},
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
    // The rank of an account below the viewer's, offered to change.
    let mut rank_choices = Vec::new();
    let mut current_rank = None;
    let mut rights_url = None;
    let mut groups: Vec<(String, GridBox)> = Vec::new();
    let mut account_summary = None;
    if model.is_account_table()
        && let Ok(pk) = id.parse::<Pk>()
        && let Some(account) = BuiltinUserEntity::find_by_id(&req.engine.db, copy_pk(&pk)).await
    {
        let rang = Rang::from(&account);
        account_summary = match account_summaries(&req.engine.db, std::slice::from_ref(&pk)).await {
            Ok(mut summaries) => summaries.remove(&pk),
            Err(e) => {
                return failure(AdminError::Db(e), &req, &admin).await;
            }
        };
        // The groups the viewer manages, ticked when the account belongs.
        if may_set_memberships(&user, &account) {
            use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

            use crate::auth::permissions::user_groups;
            let db = &req.engine.db;
            let managed = match managed_groups(&user, db).await {
                Ok(groups) => groups,
                Err(e) => {
                    return failure(AdminError::Db(e), &req, &admin).await;
                }
            };
            let member_of: Vec<i32> = match user_groups::Entity::find()
                .filter(user_groups::Column::UserId.eq(copy_pk(&account.id)))
                .all(db)
                .await
            {
                Ok(rows) => rows.into_iter().map(|m| m.groupe_id).collect(),
                Err(e) => {
                    return failure(AdminError::Db(e), &req, &admin).await;
                }
            };
            groups = managed
                .into_iter()
                .map(|g| {
                    let group_box = GridBox {
                        name: group_box(g.id),
                        ticked: member_of.contains(&g.id),
                    };
                    (g.nom, group_box)
                })
                .collect();
        }
        if may_set(&user, &account).is_ok() {
            rights_url = Some(paths.rights_of(key, &id));
        }
        if rang < user.rang && account.id != user.id {
            rank_choices = crate::admin::router::permission::rank::rank_choices(user.rang);
            current_rank = Some(rank_key(rang));
        }
    }

    // A group: its rights grid for whoever may set it, its transfer for a
    // dirigeant, and who took it back if it waits for a responsable.
    let mut transfer_receivers = Vec::new();
    let mut taken_by = None;
    if key == GROUPES
        && let Ok(group_id) = id.parse::<i32>()
        && let Ok(Some(group)) = <Entity as sea_orm::EntityTrait>::find_by_id(group_id)
            .one(&req.engine.db)
            .await
    {
        use crate::auth::gate::account::group_transfer;
        if may_set_group(&user, &group).is_ok() {
            rights_url = Some(paths.rights_of(key, &id));
        }
        let db = &req.engine.db;
        let found = async {
            let taken = group_transfer::taken_by(&[group_id], db).await?;
            let receivers = if user.rang >= Rang::Dirigeant {
                group_transfer::receivers(&group, db).await?
            } else {
                Vec::new()
            };
            Ok::<_, DbErr>((taken, receivers))
        };
        match found.await {
            Ok((taken, receivers)) => {
                taken_by = taken.get(&group_id).cloned();
                transfer_receivers = receivers
                    .into_iter()
                    .map(|(id, name)| (id.to_string(), name))
                    .collect();
            }
            Err(e) => {
                return failure(AdminError::Db(e), &req, &admin).await;
            }
        }
    }

    chrome(&mut req, &admin, &site, &user, key, Page::Detail);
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
        rights: rights_url,
        rank: (!rank_choices.is_empty()).then(|| RankForm {
            action: paths.rank_of(key),
            object_id: id.clone(),
            choices: rank_choices,
            current: current_rank,
        }),
    };
    let sheet = DetailSheet {
        object_id: id.clone(),
        fields: detail_fields(model, &entry, &detail_columns),
        account: account_summary,
    };
    let memberships = (!groups.is_empty()).then(|| Memberships {
        action: paths.groups_of(key, &id),
        groups,
    });
    let transfer_url = (!transfer_receivers.is_empty()).then(|| paths.transfer_of(key, &id));
    let transfer = (taken_by.is_some() || transfer_url.is_some()).then_some(TransferChoice {
        taken_by,
        action: transfer_url,
        receivers: transfer_receivers,
    });
    put(
        &mut req,
        &DetailContext {
            resource: ResourceRef::new(key, model.title()),
            resource_key: key,
            current_page: "detail",
            actions,
            sheet,
            memberships,
            transfer,
            delete_url: (rights.can_delete || rights.can_delete_own)
                .then(|| paths.delete_of(key, &id)),
            object_id: id,
        },
    )?;
    req.render(Page::Detail.template())
}

#[cfg(test)]
#[path = "tests/detail.rs"]
mod tests;
