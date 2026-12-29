//! `GET/POST {admin}/groups/{id}/transfer`: a group handed to another
//! manager. The GET shows what the transfer does (the rights the members
//! lose), writing nothing; the POST makes it, for those losses only.
use std::{collections::HashSet, sync::Arc};

use axum::{
    Extension,
    extract::{Path, Query},
    http::Method,
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::DbErr;

use crate::admin::router::permission::grid::{column_right_label, right_text, table_right_label};
use crate::{
    admin::{
        builder::{confirm_form::ConfirmForm, registered::AdminError, site::AdminSite},
        constants::form_names,
        router::{
            context::{
                Crumb, ResourceRef, TransferContext, TransferLine, insert_page_fields, put_crumbs,
            },
            page_context::{failure, insert_shared_context, unknown_resource},
            routes::AdminState,
        },
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::{AppResult, StrMap},
    auth::{
        constants::resource_key,
        gate::{
            Refusal,
            account::group_transfer::{Line, Transfer, plan, transfer_group},
            decision::refusal::RefusalReason,
        },
        permissions::group,
        user::current_user::CurrentUser,
    },
    forms::validation_form::ValidationForm,
    http::request::Request,
    schema::pk_type::{Pk, copy_pk},
    translation::t,
};

/// The hidden field carrying the losses the confirmation page showed.
const SHOWN: &str = "shown";
/// The receiver, in the detail's selector and the confirmation form.
const TO: &str = "to";

/// The box of the right at place `i` in the confirmation's list.
fn keep_box(i: usize) -> String {
    format!("keep__{i}")
}

/// A right as the confirmation names it: the table's, or a column's.
fn right_label(line: &Line, site: &AdminSite) -> (String, String) {
    let table = site
        .model(&line.resource_key)
        .map_or_else(|| line.resource_key.clone(), |m| m.title());
    let right = if line.column_name.is_empty() {
        right_text(table_right_label(line.right.name()), line.right.name())
    } else {
        format!(
            "{} : {}",
            line.column_name,
            right_text(column_right_label(line.right.name()), line.right.name())
        )
    };
    (table, right)
}

/// A `DbErr` from the gate as the message shown.
fn message(e: DbErr) -> String {
    match e {
        DbErr::Custom(message) => message,
        other => {
            crate::log::admin::group_transfer_failed(&other);
            Refusal::new(RefusalReason::WriteFailed).message()
        }
    }
}

pub(crate) async fn transfer_view(
    Path((resource, id)): Path<(String, String)>,
    Query(params): Query<StrMap>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    mut req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    let Ok(group_id) = id.parse::<i32>() else {
        return unknown_resource(&resource);
    };
    if model.key() != resource_key::GROUPS {
        return unknown_resource(&resource);
    }
    let paths = &admin.paths;
    let back = paths.detail_of(&site, model.key(), &id);
    let here = paths.transfer_of(model.key(), &id);

    if req.method == Method::POST {
        return confirm_transfer(&mut req, &user, group_id, &back, &here).await;
    }

    let Some(to) = params.get(TO).and_then(|to| to.parse::<Pk>().ok()) else {
        req.notices
            .error(t(runique_i18n::keys::admin::transfer::error::UNSUITABLE))
            .await;
        return Ok(Redirect::to(&back).into_response());
    };
    let plan = match plan(&user, group_id, copy_pk(&to), &req.engine.db).await {
        Ok(plan) => plan,
        Err(DbErr::Custom(message)) => {
            req.notices.error(message).await;
            return Ok(Redirect::to(&back).into_response());
        }
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };

    insert_shared_context(&mut req, &admin, &site, &user, model.key(), Page::Transfer);
    insert_admin_messages(&mut req.context, "transfer");
    let list_url = paths.list_of(model.key());
    put_crumbs(
        &mut req,
        &[
            Crumb::link(model.title(), &list_url),
            Crumb::link(&plan.group.name, &back),
            Crumb::here(t(runique_i18n::keys::admin::transfer::label::TITLE)),
        ],
    );
    insert_page_fields(
        &mut req,
        &TransferContext {
            resource: ResourceRef::new(model.key(), model.title()),
            current_page: "transfer",
            list_url,
            detail_url: back,
            form_action: here,
            group: plan.group.name,
            from: plan.from,
            to: plan.to.username,
            to_id: to.to_string(),
            lines: plan
                .lines
                .iter()
                .enumerate()
                .map(|(i, line)| {
                    let (table, right) = right_label(line, &site);
                    TransferLine {
                        name: keep_box(i),
                        table,
                        right,
                        // The defaults (decided): a group handed over sideways
                        // loses what its new manager lacks until ticked.
                        kept: false,
                        keepable: line.keepable,
                    }
                })
                .collect(),
            shown: plan.losses,
        },
    )?;
    req.render(Page::Transfer.template())
}

/// The confirmed transfer: made, or shown again when the rights at stake
/// changed since the page was.
async fn confirm_transfer(
    req: &mut Request,
    user: &CurrentUser,
    group_id: i32,
    back: &str,
    here: &str,
) -> AppResult<Response> {
    let form = req.form::<ConfirmForm<group::Entity>>(form_names::TRANSFER);
    let field = |name: &str| req.prisme.data.get(name).cloned().unwrap_or_default();
    let (to, shown) = (field(TO), field(SHOWN));
    let outcome = match ValidationForm::try_form(form, req).await {
        Err(_) => {
            Err(t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned())
        }
        Ok(_) => match (
            to.parse::<Pk>(),
            crate::admin::ticked_boxes::<usize, HashSet<usize>>(req, "keep__"),
        ) {
            (Err(_), _) => {
                Err(t(runique_i18n::keys::admin::transfer::error::UNSUITABLE).into_owned())
            }
            (_, None) => Err(Refusal::new(RefusalReason::NoRight).message()),
            (Ok(to), Some(keep)) => {
                transfer_group(user, group_id, to, &shown, &keep, &req.engine.db)
                    .await
                    .map_err(message)
            }
        },
    };
    match outcome {
        Ok(Transfer::Done) => {
            req.notices
                .success(t(runique_i18n::keys::admin::transfer::info::SUCCESS))
                .await;
            Ok(Redirect::to(back).into_response())
        }
        Ok(Transfer::Changed) => {
            req.notices
                .warning(t(runique_i18n::keys::admin::transfer::error::CHANGED))
                .await;
            let again = format!("{here}?{TO}={}", urlencoding::encode(&to));
            Ok(Redirect::to(&again).into_response())
        }
        Err(message) => {
            req.notices.error(message).await;
            Ok(Redirect::to(back).into_response())
        }
    }
}
