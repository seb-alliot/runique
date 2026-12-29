//! A group handed to another responsable, decided by a dirigeant alone. The
//! receiver is an active account of rank admin or above, checked in the
//! write's own `WHERE`. Handed to an admin, the group keeps only what his
//! grid covers, stored: the rights its members lose are shown first, and the
//! write goes through only for the losses the dirigeant saw.
use std::collections::HashMap;

use sea_orm::{
    ActiveValue, ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, QueryFilter,
    QueryOrder, QuerySelect, TransactionTrait,
    sea_query::{Expr, Query},
};

use super::rights_grid::{describe, from_rows};
use crate::auth::gate::decision::refusal::{Refusal, RefusalReason};
use crate::{
    aliases::ADb,
    auth::{
        constants::resource_key,
        history::{ActionLog, insert_rows, log_action},
        permissions::{
            group, group_rights, group_rows_within, rank::Rang, rights::Crud, user_groups,
        },
        user::{self, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
    translation::t,
};

fn refused(reason: RefusalReason) -> DbErr {
    DbErr::Custom(Refusal::new(reason).message())
}

/// The refusal of a receiver that doesn't qualify. One message whatever the
/// cause: the selector offers only valid receivers, so this answers a forged
/// form or a race, and the cause goes to the logs.
fn unsuitable(cause: &str) -> DbErr {
    tracing::info!(
        cause,
        "{}",
        crate::translation::t(
            runique_i18n::keys::framework::auth::log::GROUP_TRANSFER_REFUSED_UNSUITABLE_RECEIVER
        )
    );
    DbErr::Custom(t(runique_i18n::keys::admin::transfer::error::UNSUITABLE).into_owned())
}

/// The accounts that may receive a group: active, of rank admin or above.
fn may_receive() -> Condition {
    Condition::all().add(user::Column::IsActive.eq(true)).add(
        Condition::any()
            .add(user::Column::IsAdmin.eq(true))
            .add(user::Column::IsDirigeant.eq(true))
            .add(user::Column::IsSuperuser.eq(true)),
    )
}

/// The accounts group `group` may be handed to, by name.
pub(crate) async fn receivers<C: ConnectionTrait>(
    group: &group::Model,
    db: &C,
) -> Result<Vec<(Pk, String)>, DbErr> {
    user::Entity::find()
        .select_only()
        .columns([user::Column::Id, user::Column::Username])
        .filter(may_receive())
        .filter(user::Column::Id.ne(copy_pk(&group.responsable_id)))
        .order_by_asc(user::Column::Username)
        .into_tuple()
        .all(db)
        .await
}

/// Who took back each of the groups `ids` waiting for a responsable, by
/// group id. Two queries at most: the groups, then their takers' names.
pub(crate) async fn taken_by<C: ConnectionTrait>(
    ids: &[i32],
    db: &C,
) -> Result<HashMap<i32, String>, DbErr> {
    let taken: Vec<(i32, Option<Pk>)> = group::Entity::find()
        .select_only()
        .columns([group::Column::Id, group::Column::ReprisPar])
        .filter(group::Column::Id.is_in(ids.iter().copied()))
        .filter(group::Column::ReprisPar.is_not_null())
        .into_tuple()
        .all(db)
        .await?;
    if taken.is_empty() {
        return Ok(Default::default());
    }
    let names: HashMap<Pk, String> = user::Entity::find()
        .select_only()
        .columns([user::Column::Id, user::Column::Username])
        .filter(user::Column::Id.is_in(taken.iter().filter_map(|(_, by)| by.as_ref().map(copy_pk))))
        .into_tuple::<(Pk, String)>()
        .all(db)
        .await?
        .into_iter()
        .collect();
    Ok(taken
        .into_iter()
        .filter_map(|(id, by)| Some((id, names.get(&by?)?.clone())))
        .collect())
}

/// One right the group holds and the receiver doesn't: kept, the receiver
/// gets it and the members keep it; not kept, the members lose it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    pub resource_key: String,
    /// Empty for the table's right.
    pub colonne: String,
    pub right: Crud,
    /// False for a full right on the groups: never given to an admin.
    pub keepable: bool,
}

/// What handing a group over does, before anything is written.
pub(crate) struct Plan {
    pub group: group::Model,
    pub from: String,
    pub to: user::Model,
    /// The rights to keep or lose, in the grid's order; empty when the
    /// receiver covers the whole group.
    pub lines: Vec<Line>,
    /// The same lines as the gate compares them: the page sends it back.
    pub losses: String,
    rows: Vec<group_rights::Model>,
    /// The receiver's own grid, when he is an admin.
    grid: Option<Vec<group_rights::Model>>,
}

/// The rows of `kept` as stored rows, for the history's description.
fn as_rows(kept: &[group_rights::ActiveModel]) -> Vec<group_rights::Model> {
    let flag = |v: &ActiveValue<bool>| v.clone().take().unwrap_or(false);
    kept.iter()
        .map(|a| group_rights::Model {
            id: 0,
            groupe_id: a.groupe_id.clone().take().flatten(),
            user_id: a.user_id.clone().take().flatten(),
            resource_key: a.resource_key.clone().take().unwrap_or_default(),
            colonne: a.colonne.clone().take().unwrap_or_default(),
            can_create: flag(&a.can_create),
            can_read: flag(&a.can_read),
            can_read_own: flag(&a.can_read_own),
            can_update: flag(&a.can_update),
            can_update_own: flag(&a.can_update_own),
            can_delete: flag(&a.can_delete),
            can_delete_own: flag(&a.can_delete_own),
        })
        .collect()
}

/// `row` as a new row to insert.
fn fresh(row: &group_rights::Model) -> group_rights::ActiveModel {
    use sea_orm::Set;
    group_rights::ActiveModel {
        groupe_id: Set(row.groupe_id),
        user_id: Set(row.user_id.as_ref().map(copy_pk)),
        resource_key: Set(row.resource_key.clone()),
        colonne: Set(row.colonne.clone()),
        can_create: Set(row.can_create),
        can_read: Set(row.can_read),
        can_read_own: Set(row.can_read_own),
        can_update: Set(row.can_update),
        can_update_own: Set(row.can_update_own),
        can_delete: Set(row.can_delete),
        can_delete_own: Set(row.can_delete_own),
        ..Default::default()
    }
}

/// Each right `rows` grant that `kept` no longer does, in the grid's order.
fn lines(rows: &[group_rights::Model], kept: &[group_rights::Model]) -> Vec<Line> {
    const COLUMN: [Crud; 3] = [Crud::Read, Crud::Create, Crud::Update];
    let mut sorted: Vec<&group_rights::Model> = rows.iter().collect();
    sorted.sort_by(|a, b| (&a.resource_key, &a.colonne).cmp(&(&b.resource_key, &b.colonne)));
    let mut out = Vec::new();
    for row in sorted {
        let after = kept
            .iter()
            .find(|k| k.resource_key == row.resource_key && k.colonne == row.colonne);
        let rights: &[Crud] = if row.colonne.is_empty() {
            &Crud::ALL
        } else {
            &COLUMN
        };
        for &right in rights {
            let had = row.has(right);
            let keeps = after.is_some_and(|k| k.has(right));
            if had && !keeps {
                let full_on_groups = row.resource_key == resource_key::GROUPES
                    && row.colonne.is_empty()
                    && matches!(right, Crud::Read | Crud::Update | Crud::Delete);
                out.push(Line {
                    resource_key: row.resource_key.clone(),
                    colonne: row.colonne.clone(),
                    right,
                    keepable: !full_on_groups,
                });
            }
        }
    }
    out
}

/// `lines` as the gate compares them.
fn shown_of(lines: &[Line]) -> String {
    lines
        .iter()
        .map(|l| format!("{}.{}.{}", l.resource_key, l.colonne, l.right.name()))
        .collect::<Vec<_>>()
        .join(",")
}

/// `grid`, the receiver's, with the rights of `keep` added.
fn widened(grid: &[group_rights::Model], to: &Pk, keep: &[Line]) -> Vec<group_rights::Model> {
    let mut grid = grid.to_vec();
    for line in keep {
        let at = match grid
            .iter()
            .position(|r| r.resource_key == line.resource_key && r.colonne == line.colonne)
        {
            Some(at) => at,
            None => {
                grid.push(group_rights::Model {
                    id: 0,
                    groupe_id: None,
                    user_id: Some(copy_pk(to)),
                    resource_key: line.resource_key.clone(),
                    colonne: line.colonne.clone(),
                    can_create: false,
                    can_read: false,
                    can_read_own: false,
                    can_update: false,
                    can_update_own: false,
                    can_delete: false,
                    can_delete_own: false,
                });
                grid.len() - 1
            }
        };
        grid[at].tick(line.right);
    }
    grid
}

/// The transfer of group `groupe_id` to `to`, as `actor` would make it.
/// Refused for anyone below dirigeant, for a missing group, for a receiver
/// that doesn't qualify or already answers for it, and for an admin
/// receiving a group with ranked members (an admin's group holds site
/// accounts only).
pub(crate) async fn plan<C: ConnectionTrait>(
    actor: &CurrentUser,
    groupe_id: i32,
    to: Pk,
    db: &C,
) -> Result<Plan, DbErr> {
    if actor.rang < Rang::Dirigeant {
        return Err(refused(RefusalReason::RankTooLow));
    }
    let Some(group) = group::Entity::find_by_id(groupe_id).one(db).await? else {
        return Err(refused(RefusalReason::NotFound));
    };
    if to == group.responsable_id {
        return Err(unsuitable("already the responsable"));
    }
    let Some(receiver) = user::Entity::find_by_id(copy_pk(&to))
        .filter(may_receive())
        .one(db)
        .await?
    else {
        return Err(unsuitable("missing, inactive or below admin"));
    };
    let from = user::Entity::find_by_id(copy_pk(&group.responsable_id))
        .one(db)
        .await?
        .map(|u| u.username)
        .unwrap_or_default();
    let rows = group_rights::Entity::find()
        .filter(group_rights::Column::GroupeId.eq(groupe_id))
        .all(db)
        .await?;
    if Rang::from(&receiver) != Rang::Admin {
        let losses = String::new();
        return Ok(Plan {
            group,
            from,
            to: receiver,
            lines: Vec::new(),
            losses,
            rows,
            grid: None,
        });
    }

    let members: Vec<Pk> = user_groups::Entity::find()
        .select_only()
        .column(user_groups::Column::UserId)
        .filter(user_groups::Column::GroupeId.eq(groupe_id))
        .into_tuple()
        .all(db)
        .await?;
    let ranked = user::Entity::find()
        .filter(user::Column::Id.is_in(members))
        .filter(
            Condition::any()
                .add(user::Column::IsAdmin.eq(true))
                .add(user::Column::IsDirigeant.eq(true))
                .add(user::Column::IsSuperuser.eq(true)),
        )
        .one(db)
        .await?;
    if ranked.is_some() {
        tracing::info!(
            "{}",
            crate::translation::t(
                runique_i18n::keys::framework::auth::log::GROUP_TRANSFER_REFUSED_RANKED_MEMBERS_ADMIN
            )
        );
        return Err(DbErr::Custom(
            t(runique_i18n::keys::admin::transfer::error::RANKED_MEMBERS).into_owned(),
        ));
    }
    let grid = group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(to))
        .all(db)
        .await?;
    let kept = as_rows(&group_rows_within(groupe_id, &rows, &grid));
    let lines = lines(&rows, &kept);
    let losses = shown_of(&lines);
    Ok(Plan {
        group,
        from,
        to: receiver,
        lines,
        losses,
        rows,
        grid: Some(grid),
    })
}

/// The outcome of a confirmed transfer.
pub(crate) enum Transfer {
    Done,
    /// The rights at stake changed since the dirigeant saw them: nothing
    /// written, shown again.
    Changed,
}

/// Hands group `groupe_id` to `to`, as `actor`, if the rights at stake are
/// exactly `shown` (what the confirmation page listed). The lines of `keep`,
/// by their place in that list, go to the receiver's grid; the group keeps what that grid then covers,
/// stored. One transaction: the receiver's grid, the group's rows, the
/// responsable (`repris_par` emptied: the group is handed over), their
/// history rows. A right to keep that isn't at stake, or a full right on
/// the groups, refuses the whole.
pub(crate) async fn transfer_group(
    actor: &CurrentUser,
    groupe_id: i32,
    to: Pk,
    shown: &str,
    keep: &std::collections::HashSet<usize>,
    db: &ADb,
) -> Result<Transfer, DbErr> {
    let txn = db.begin().await?;
    let plan = plan(actor, groupe_id, copy_pk(&to), &txn).await?;
    if plan.losses != shown {
        return Ok(Transfer::Changed);
    }
    if keep
        .iter()
        .any(|&i| plan.lines.get(i).is_none_or(|l| !l.keepable))
    {
        return Err(refused(RefusalReason::NoRight));
    }
    let keep: Vec<Line> = keep.iter().map(|&i| plan.lines[i].clone()).collect();

    // The receiver qualifies again in the write itself, and the group still
    // answers to whom the plan read.
    let qualifies = Query::select()
        .expr(Expr::val(1))
        .from(user::Entity)
        .cond_where(may_receive().add(user::Column::Id.eq(copy_pk(&to))))
        .to_owned();
    let written = group::Entity::update_many()
        .col_expr(group::Column::ResponsableId, Expr::value(copy_pk(&to)))
        .col_expr(group::Column::ReprisPar, Expr::value(Option::<Pk>::None))
        .filter(group::Column::Id.eq(groupe_id))
        .filter(group::Column::ResponsableId.eq(copy_pk(&plan.group.responsable_id)))
        .filter(Expr::exists(qualifies))
        .exec(&txn)
        .await?;
    if written.rows_affected != 1 {
        return Err(unsuitable("changed during the transfer"));
    }

    let mut summary = serde_json::json!({
        "responsable": { "old": plan.from, "new": plan.to.username }
    });
    if let Some(grid) = plan.grid {
        let grid_after = widened(&grid, &to, &keep);
        if !keep.is_empty() {
            group_rights::Entity::delete_many()
                .filter(group_rights::Column::UserId.eq(copy_pk(&to)))
                .exec(&txn)
                .await?;
            insert_rows(&txn, grid_after.iter().map(fresh).collect()).await?;
            let rights = serde_json::json!({
                "droits": {
                    "old": describe(&from_rows(&grid)),
                    "new": describe(&from_rows(&grid_after)),
                }
            });
            log_action(
                &txn,
                ActionLog {
                    user_id: copy_pk(&actor.id),
                    username: &actor.username,
                    resource_key: resource_key::USERS,
                    object_pk: &to.to_string(),
                    object_repr: &plan.to.username,
                    action: "rights",
                    summary: Some(rights.to_string()),
                    batch_id: None,
                },
            )
            .await?;
        }
        let kept = group_rows_within(groupe_id, &plan.rows, &grid_after);
        let before = describe(&from_rows(&plan.rows));
        let after = describe(&from_rows(&as_rows(&kept)));
        group_rights::Entity::delete_many()
            .filter(group_rights::Column::GroupeId.eq(groupe_id))
            .exec(&txn)
            .await?;
        insert_rows(&txn, kept).await?;
        if after != before {
            summary["droits"] = serde_json::json!({ "old": before, "new": after });
        }
    }
    log_action(
        &txn,
        ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key: resource_key::GROUPES,
            object_pk: &groupe_id.to_string(),
            object_repr: &plan.group.nom,
            action: "transfer",
            summary: Some(summary.to_string()),
            batch_id: None,
        },
    )
    .await?;
    txn.commit().await?;
    Ok(Transfer::Done)
}

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/group_transfer.rs"]
mod tests;
