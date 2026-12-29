//! `GET {admin}/history` and `GET {admin}/history/{id}`: the writes the admin
//! traced, for the models the account fully reads, each diff cut to the
//! columns it reads.
use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, Query},
    response::Response,
};
use sea_orm::{ColumnTrait, DbErr, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder};
use serde_json::{Map, Value};

use super::{
    AdminPaths,
    context::{
        Crumb, HistoryChange, HistoryContext, HistoryEntryContext, HistoryFilters, HistoryLinks,
        HistoryResource, HistoryRow, Pager, insert_page_fields, put_crumbs,
    },
    page_context::{failure, insert_shared_context},
};
use crate::{
    admin::{
        builder::{
            registered::{AdminError, HistoryScope},
            site::AdminSite,
        },
        router::routes::AdminState,
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::{ADb, AppResult, StrMap},
    auth::{
        gate::{Refusal, decision::refusal::RefusalReason},
        history,
        user::current_user::CurrentUser,
    },
    http::request::Request,
    templates::display_datetime,
    translation::t,
};

/// Entries per page.
const PAGE_SIZE: u64 = 50;

/// Every action the history keeps, with its label in the filter.
pub(crate) fn actions() -> Vec<(&'static str, String)> {
    use runique_i18n::keys::admin::history::label;
    [
        ("create", label::ACTION_CREATE),
        ("update", label::ACTION_UPDATE),
        ("delete", label::ACTION_DELETE),
        ("rights", label::BADGE_RIGHTS),
        ("rank", label::BADGE_RANK),
        ("groups", label::BADGE_GROUPS),
        ("transfer", label::BADGE_TRANSFER),
        ("reset_password", label::BADGE_RESET_PASSWORD),
    ]
    .into_iter()
    .map(|(action, key)| (action, t(key).into_owned()))
    .collect()
}

/// `entry` as the pages show it, for the scope of its model.
fn row(entry: &history::Model, scope: &HistoryScope, paths: &AdminPaths) -> HistoryRow {
    let has_changes = !changes(entry, scope).is_empty();
    HistoryRow {
        id: entry.id,
        created_at: display_datetime(&entry.created_at),
        username: entry.username.clone(),
        resource_key: entry.resource_key.clone(),
        resource_title: scope.title.clone(),
        object_pk: entry.object_pk.clone(),
        object_label: (scope.label_readable && entry.object_repr != entry.object_pk)
            .then(|| entry.object_repr.clone()),
        action: entry.action.clone(),
        has_changes,
        links: HistoryLinks {
            user: paths.history_with(&[("user", &entry.username)]),
            object: paths.history_with(&[
                ("resource", &entry.resource_key),
                ("object", &entry.object_pk),
            ]),
            entry: has_changes.then(|| paths.history_entry_of(entry.id)),
        },
    }
}

/// The columns `entry` changed that `scope` lets the account read.
fn changes(entry: &history::Model, scope: &HistoryScope) -> Vec<HistoryChange> {
    let shown = |value: Option<&Value>| match value {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    let Some(summary) = entry
        .summary
        .as_deref()
        .and_then(|s| serde_json::from_str::<Map<String, Value>>(s).ok())
    else {
        return Vec::new();
    };
    summary
        .into_iter()
        .filter(|(column, _)| scope.readable.allows(column))
        .map(|(column, diff)| HistoryChange {
            old: shown(diff.get("old")),
            new: shown(diff.get("new")),
            column,
        })
        .collect()
}

/// What the page is asked to show, each filter empty when it isn't set.
struct Asked {
    resource: String,
    object: String,
    action: String,
    user: String,
}

impl Asked {
    /// One page of the entries of `scopes`, the models this account fully
    /// reads (a filter on another is empty), and the number of pages.
    async fn entries(
        &self,
        db: &ADb,
        scopes: &[HistoryScope],
        page: u64,
    ) -> Result<(Vec<history::Model>, u64), DbErr> {
        let keys: Vec<&str> = scopes
            .iter()
            .map(|s| s.key)
            .filter(|key| self.resource.is_empty() || *key == self.resource)
            .collect();
        if keys.is_empty() {
            return Ok((Vec::new(), 1));
        }
        let mut query = history::Entity::find().filter(history::Column::ResourceKey.is_in(keys));
        for (column, value) in [
            (history::Column::ObjectPk, &self.object),
            (history::Column::Action, &self.action),
            (history::Column::Username, &self.user),
        ] {
            if !value.is_empty() {
                query = query.filter(column.eq(value.as_str()));
            }
        }
        let pages = query
            .order_by_desc(history::Column::Id)
            .paginate(db, PAGE_SIZE);
        let total = pages.num_pages().await?;
        let entries = pages.fetch_page(page - 1).await?;
        Ok((entries, total.max(1)))
    }
}

pub(crate) async fn history_view(
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    Query(params): Query<StrMap>,
    mut req: Request,
) -> AppResult<Response> {
    let db = req.engine.db.clone();
    let scopes = site.history_scopes(&db, &user);
    let param = |key: &str| params.get(key).cloned().unwrap_or_default();
    let asked = Asked {
        resource: param("resource"),
        object: param("object"),
        action: param("action"),
        user: param("user"),
    };
    let page = params
        .get("page")
        .and_then(|p| p.parse::<u64>().ok())
        .unwrap_or(1)
        .max(1);

    let (entries, total_pages) = match asked.entries(&db, &scopes, page).await {
        Ok(found) => found,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    let entries = entries
        .iter()
        .filter_map(|entry| {
            let scope = scopes.iter().find(|s| s.key == entry.resource_key)?;
            Some(row(entry, scope, &admin.paths))
        })
        .collect();

    insert_shared_context(&mut req, &admin, &site, &user, "", Page::History);
    insert_admin_messages(&mut req.context, "history");
    put_crumbs(
        &mut req,
        &[Crumb::here(t(
            runique_i18n::keys::admin::base::label::HISTORY,
        ))],
    );
    let history_resources: Vec<HistoryResource> = scopes
        .iter()
        .map(|s| HistoryResource {
            key: s.key,
            title: s.title.clone(),
        })
        .collect();
    let applied = [
        ("resource", &asked.resource),
        ("action", &asked.action),
        ("object", &asked.object),
        ("user", &asked.user),
    ];
    let kept: Vec<(String, String)> = applied
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    let active = applied.iter().any(|(_, value)| !value.is_empty());
    let filters = HistoryFilters {
        history_url: admin.paths.history.clone(),
        resources: history_resources,
        actions: actions(),
        resource: asked.resource,
        object: asked.object,
        action: asked.action,
        user: asked.user,
        active,
    };
    // One size of page, no selector for it.
    let pager = Pager::new(
        &kept,
        "page",
        "",
        page,
        Some(total_pages),
        page < total_pages,
        PAGE_SIZE,
    );
    insert_page_fields(
        &mut req,
        &HistoryContext {
            current_page: "history",
            history_url: admin.paths.history.clone(),
            entries,
            filters,
            pager,
        },
    )?;
    req.render(Page::History.template())
}

pub(crate) async fn history_entry_view(
    Path(id): Path<i64>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    mut req: Request,
) -> AppResult<Response> {
    let db = req.engine.db.clone();
    let not_found = AdminError::Refused(Refusal::new(RefusalReason::NotFound));
    let entry = match history::Entity::find_by_id(id).one(&db).await {
        Ok(Some(entry)) => entry,
        Ok(None) => return failure(not_found, &req, &admin).await,
        Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
    };
    // An entry of a model this account doesn't fully read is refused like a
    // missing one: its existence tells nothing either.
    let scopes = site.history_scopes(&db, &user);
    let Some(scope) = scopes.iter().find(|s| s.key == entry.resource_key) else {
        return failure(not_found, &req, &admin).await;
    };

    insert_shared_context(&mut req, &admin, &site, &user, "", Page::HistoryDiff);
    insert_admin_messages(&mut req.context, "history");
    put_crumbs(
        &mut req,
        &[
            Crumb::link(
                t(runique_i18n::keys::admin::base::label::HISTORY),
                &admin.paths.history,
            ),
            Crumb::here(format!("#{}", entry.id)),
        ],
    );
    insert_page_fields(
        &mut req,
        &HistoryEntryContext {
            current_page: "history",
            history_url: admin.paths.history.clone(),
            entry: row(&entry, scope, &admin.paths),
            changes: changes(&entry, scope),
        },
    )?;
    req.render(Page::HistoryDiff.template())
}

#[cfg(test)]
#[path = "tests/history.rs"]
mod tests;
