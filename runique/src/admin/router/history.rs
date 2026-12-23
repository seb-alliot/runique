//! `GET {admin}/history` and `GET {admin}/history/{id}`: the writes the admin
//! traced, for the models the account fully reads, each diff cut to the
//! columns it reads.
use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, Query},
    response::Response,
};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder};
use serde_json::{Map, Value};

use super::{
    AdminPaths, chrome,
    context::{
        Crumb, HistoryChange, HistoryContext, HistoryEntryContext, HistoryFilters, HistoryLinks,
        HistoryResource, HistoryRow, Pager, put, put_crumbs,
    },
    failure,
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
    auth::{
        current_user::CurrentUser,
        gate::{Refusal, refusal::RefusalReason},
        history,
    },
    http::request::Request,
    templates::static_tera::display_datetime,
    translation::t,
    utils::aliases::{AppResult, StrMap},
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
    let (resource, object, action, username) = (
        param("resource"),
        param("object"),
        param("action"),
        param("user"),
    );
    let page = params
        .get("page")
        .and_then(|p| p.parse::<u64>().ok())
        .unwrap_or(1)
        .max(1);

    // Only the models this account fully reads; a filter on another is empty.
    let keys: Vec<&str> = scopes
        .iter()
        .map(|s| s.key)
        .filter(|key| resource.is_empty() || *key == resource)
        .collect();
    let (entries, total_pages) = if keys.is_empty() {
        (Vec::new(), 1)
    } else {
        let mut query = history::Entity::find().filter(history::Column::ResourceKey.is_in(keys));
        if !object.is_empty() {
            query = query.filter(history::Column::ObjectPk.eq(object.as_str()));
        }
        if !action.is_empty() {
            query = query.filter(history::Column::Action.eq(action.as_str()));
        }
        if !username.is_empty() {
            query = query.filter(history::Column::Username.eq(username.as_str()));
        }
        let pages = query
            .order_by_desc(history::Column::Id)
            .paginate(&db, PAGE_SIZE);
        let found = match pages.num_pages().await {
            Ok(total) => pages.fetch_page(page - 1).await.map(|rows| (rows, total)),
            Err(e) => Err(e),
        };
        let (rows, total) = match found {
            Ok(found) => found,
            Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
        };
        let entries = rows
            .iter()
            .filter_map(|entry| {
                let scope = scopes.iter().find(|s| s.key == entry.resource_key)?;
                Some(row(entry, scope, &admin.paths))
            })
            .collect();
        (entries, total.max(1))
    };

    chrome(&mut req, &admin, &site, &user, "", Page::History);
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
        ("resource", &resource),
        ("action", &action),
        ("object", &object),
        ("user", &username),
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
        resource,
        object,
        action,
        user: username,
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
    put(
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

    chrome(&mut req, &admin, &site, &user, "", Page::HistoryDiff);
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
    put(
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
mod tests {
    use super::row;
    use crate::{
        admin::{builder::registered::HistoryScope, router::AdminPaths},
        auth::{gate::rights::ReadableColumns, history},
    };

    fn entry(object_repr: &str) -> history::Model {
        history::Model {
            id: 1,
            resource_key: "users".into(),
            object_pk: "7".into(),
            object_repr: object_repr.into(),
            action: "update".into(),
            user_id: crate::schema::pk::Pk::default(),
            username: "carol".into(),
            created_at: chrono::Utc::now().naive_utc(),
            summary: None,
            batch_id: None,
        }
    }

    fn scope(label_readable: bool) -> HistoryScope {
        HistoryScope {
            key: "users",
            title: "Users".into(),
            readable: ReadableColumns::All,
            label_readable,
        }
    }

    /// The label is a column's value: shown only with that column's read
    /// right, else the row is named by its key alone.
    #[test]
    fn the_label_shows_only_when_its_column_is_readable() {
        let paths = AdminPaths::new("/admin");
        let shown = row(&entry("bob"), &scope(true), &paths);
        assert_eq!(shown.object_label.as_deref(), Some("bob"));
        let hidden = row(&entry("bob"), &scope(false), &paths);
        assert_eq!(hidden.object_label, None);
    }

    /// A label that is only the key repeats nothing worth showing.
    #[test]
    fn a_label_equal_to_the_key_is_not_shown() {
        let paths = AdminPaths::new("/admin");
        assert_eq!(row(&entry("7"), &scope(true), &paths).object_label, None);
    }
}
