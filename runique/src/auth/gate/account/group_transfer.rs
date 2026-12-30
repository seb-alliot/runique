//! A group handed to another manager, decided by a director alone. The
//! receiver is an active account of rank admin or above, checked in the
//! write's own `WHERE`. Handed to an admin, the group keeps only what his
//! grid covers, stored: the rights its members lose are shown first, and the
//! write goes through only for the losses the director saw.
use std::collections::HashMap;

use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, TransactionTrait,
    sea_query::{Expr, Query},
};

use super::rights_grid::{ADMIN_GROUP_RIGHTS, describe, log_rights_change};
use crate::auth::gate::{
    GateError,
    decision::refusal::{Refusal, RefusalReason},
};
use crate::{
    aliases::ADb,
    auth::{
        constants::resource_key,
        history::{ActionLog, log_action},
        permissions::{
            ColumnRight, Permission, RightsOwner, grid_within, group,
            rank::Rank,
            rights::{Crud, CrudAction},
            user_groups,
        },
        user::{self, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
};

/// The refusal of a receiver that doesn't qualify, its cause for the logs
/// alone.
fn unsuitable(cause: &str) -> GateError {
    crate::log::auth::group_transfer_refused_receiver(cause);
    Refusal::already_logged(RefusalReason::UnsuitableReceiver).into()
}

/// The accounts that may receive a group: active, of rank admin or above.
fn may_receive() -> Condition {
    Condition::all().add(user::Column::IsActive.eq(true)).add(
        Condition::any()
            .add(user::Column::IsAdmin.eq(true))
            .add(user::Column::IsDirector.eq(true))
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
        .filter(user::Column::Id.ne(copy_pk(&group.manager_id)))
        .order_by_asc(user::Column::Username)
        .into_tuple()
        .all(db)
        .await
}

/// Who took back each of the groups `ids` waiting for a manager, by
/// group id. Two queries at most: the groups, then their takers' names.
pub(crate) async fn taken_by<C: ConnectionTrait>(
    ids: &[i32],
    db: &C,
) -> Result<HashMap<i32, String>, DbErr> {
    let taken: Vec<(i32, Option<Pk>)> = group::Entity::find()
        .select_only()
        .columns([group::Column::Id, group::Column::TakenBackBy])
        .filter(group::Column::Id.is_in(ids.iter().copied()))
        .filter(group::Column::TakenBackBy.is_not_null())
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
    pub column_name: String,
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
    group_grid: Vec<Permission>,
    /// The receiver's own grid, when he is an admin.
    receiver_grid: Option<Vec<Permission>>,
}

/// Each right of `grid` that `kept` no longer has, in the grid's order.
fn lines(grid: &[Permission], kept: &[Permission]) -> Vec<Line> {
    let mut tables: Vec<&Permission> = grid.iter().collect();
    tables.sort_by_key(|table| &table.resource_key);
    let mut out = Vec::new();
    for table in tables {
        let key = &table.resource_key;
        let after = kept.iter().find(|k| &k.resource_key == key);
        let mut lose = |column_name: &str, right: Crud, keepable: bool| {
            out.push(Line {
                resource_key: key.clone(),
                column_name: column_name.to_string(),
                right,
                keepable,
            });
        };
        for right in Crud::ALL {
            if table.crud.has(right) && !after.is_some_and(|k| k.crud.has(right)) {
                let full_on_groups =
                    key == resource_key::GROUPS && !ADMIN_GROUP_RIGHTS.contains(&right);
                lose("", right, !full_on_groups);
            }
        }
        let mut columns: Vec<&ColumnRight> = table.columns.iter().collect();
        columns.sort_by_key(|column| &column.column_name);
        for column in columns {
            let after = after.and_then(|k| k.column(&column.column_name));
            for right in ColumnRight::RIGHTS {
                if column.has(right) && !after.is_some_and(|k| k.has(right)) {
                    lose(&column.column_name, right, true);
                }
            }
        }
    }
    out
}

/// `lines` as the gate compares them.
fn shown_of(lines: &[Line]) -> String {
    lines
        .iter()
        .map(|l| format!("{}.{}.{}", l.resource_key, l.column_name, l.right.name()))
        .collect::<Vec<_>>()
        .join(",")
}

/// `grid`, the receiver's, with the rights of `keep` added.
fn widened(grid: &[Permission], keep: &[Line]) -> Vec<Permission> {
    let mut grid = grid.to_vec();
    for line in keep {
        let mut added = Permission::zeroed(line.resource_key.clone());
        if line.column_name.is_empty() {
            added.crud = CrudAction::from_fn(|right| right == line.right);
        } else {
            added.columns = vec![ColumnRight::from_fn(&line.column_name, |right| {
                right == line.right
            })];
        }
        match grid
            .iter_mut()
            .find(|table| table.resource_key == line.resource_key)
        {
            Some(table) => table.merge_from(&added),
            None => grid.push(added),
        }
    }
    grid
}

/// The transfer of group `group_id` to `to`, as `actor` would make it.
/// Refused for anyone below director, for a missing group, for a receiver
/// that doesn't qualify or already answers for it, and for an admin
/// receiving a group with ranked members (an admin's group holds site
/// accounts only).
pub(crate) async fn plan<C: ConnectionTrait>(
    actor: &CurrentUser,
    group_id: i32,
    to: Pk,
    db: &C,
) -> Result<Plan, GateError> {
    if actor.rank < Rank::Director {
        return Err(RefusalReason::RankTooLow.into());
    }
    let Some(group) = group::Entity::find_by_id(group_id).one(db).await? else {
        return Err(RefusalReason::NotFound.into());
    };
    if to == group.manager_id {
        return Err(unsuitable("already the manager"));
    }
    let Some(receiver) = user::Entity::find_by_id(copy_pk(&to))
        .filter(may_receive())
        .one(db)
        .await?
    else {
        return Err(unsuitable("missing, inactive or below admin"));
    };
    let from = user::Entity::find_by_id(copy_pk(&group.manager_id))
        .one(db)
        .await?
        .map(|u| u.username)
        .unwrap_or_default();
    let group_grid = RightsOwner::Group(group_id).grid(db).await?;
    if Rank::from(&receiver) != Rank::Admin {
        let losses = String::new();
        return Ok(Plan {
            group,
            from,
            to: receiver,
            lines: Vec::new(),
            losses,
            group_grid,
            receiver_grid: None,
        });
    }

    let members: Vec<Pk> = user_groups::Entity::find()
        .select_only()
        .column(user_groups::Column::UserId)
        .filter(user_groups::Column::GroupId.eq(group_id))
        .into_tuple()
        .all(db)
        .await?;
    let ranked = user::Entity::find()
        .filter(user::Column::Id.is_in(members))
        .filter(
            Condition::any()
                .add(user::Column::IsAdmin.eq(true))
                .add(user::Column::IsDirector.eq(true))
                .add(user::Column::IsSuperuser.eq(true)),
        )
        .one(db)
        .await?;
    if ranked.is_some() {
        crate::log::auth::group_transfer_refused_members();
        return Err(Refusal::already_logged(RefusalReason::RankedMembers).into());
    }
    let receiver_grid = RightsOwner::Account(to).grid(db).await?;
    let lines = lines(&group_grid, &grid_within(&group_grid, &receiver_grid));
    let losses = shown_of(&lines);
    Ok(Plan {
        group,
        from,
        to: receiver,
        lines,
        losses,
        group_grid,
        receiver_grid: Some(receiver_grid),
    })
}

/// The outcome of a confirmed transfer.
pub(crate) enum Transfer {
    Done,
    /// The rights at stake changed since the director saw them: nothing
    /// written, shown again.
    Changed,
}

/// Hands group `group_id` to `to`, as `actor`, if the rights at stake are
/// exactly `shown` (what the confirmation page listed). The lines of `keep`,
/// by their place in that list, go to the receiver's grid; the group keeps what that grid then covers,
/// stored. One transaction: the receiver's grid, the group's rows, the
/// manager (`taken_back_by` emptied: the group is handed over), their
/// history rows. A right to keep that isn't at stake, or a full right on
/// the groups, refuses the whole.
pub(crate) async fn transfer_group(
    actor: &CurrentUser,
    group_id: i32,
    to: Pk,
    shown: &str,
    keep: &std::collections::HashSet<usize>,
    db: &ADb,
) -> Result<Transfer, GateError> {
    let txn = db.begin().await?;
    let plan = plan(actor, group_id, copy_pk(&to), &txn).await?;
    if plan.losses != shown {
        return Ok(Transfer::Changed);
    }
    if keep
        .iter()
        .any(|&i| plan.lines.get(i).is_none_or(|l| !l.keepable))
    {
        return Err(RefusalReason::NoRight.into());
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
        .col_expr(group::Column::ManagerId, Expr::value(copy_pk(&to)))
        .col_expr(group::Column::TakenBackBy, Expr::value(Option::<Pk>::None))
        .filter(group::Column::Id.eq(group_id))
        .filter(group::Column::ManagerId.eq(copy_pk(&plan.group.manager_id)))
        .filter(Expr::exists(qualifies))
        .exec(&txn)
        .await?;
    if written.rows_affected != 1 {
        return Err(unsuitable("changed during the transfer"));
    }

    let mut summary = serde_json::json!({
        "manager": { "old": plan.from, "new": plan.to.username }
    });
    if let Some(before) = &plan.receiver_grid {
        let after = widened(before, &keep);
        if !keep.is_empty() {
            RightsOwner::Account(copy_pk(&to))
                .replace_grid(&txn, &after)
                .await?;
            let receiver = &plan.to;
            log_rights_change(
                &txn,
                actor,
                (
                    resource_key::USERS,
                    &receiver.id.to_string(),
                    &receiver.username,
                ),
                before,
                &after,
            )
            .await?;
        }
        let kept = grid_within(&plan.group_grid, &after);
        RightsOwner::Group(group_id)
            .replace_grid(&txn, &kept)
            .await?;
        let (old, new) = (describe(&plan.group_grid), describe(&kept));
        if new != old {
            summary["rights"] = serde_json::json!({ "old": old, "new": new });
        }
    }
    log_action(
        &txn,
        ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key: resource_key::GROUPS,
            object_pk: &group_id.to_string(),
            object_repr: &plan.group.name,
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
