//! An admin's own rights: the grid a director (or the superuser) ticks for
//! him, table by table and column by column. Never set from a form field of
//! the account: only this operation writes them.
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect, TransactionTrait,
};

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
            ColumnRight, Permission, RightsOwner, cut_groups_to, group, rank::Rank, rights::Crud,
            what_opens,
        },
        user::{self, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
};

/// The ticked rights of `rights`, by name, in their order.
fn names(rights: &[Crud], ticked: impl Fn(Crud) -> bool) -> String {
    rights
        .iter()
        .filter(|right| ticked(**right))
        .map(|right| right.name())
        .collect::<Vec<_>>()
        .join(", ")
}

/// `grid` as the history shows it, tables and columns sorted so the old grid
/// and the new one compare: `notes (create, read; title: read)`. Only what
/// opens something: a table without a table right, a column without a right,
/// aren't written either.
pub(in crate::auth::gate) fn describe(grid: &[Permission]) -> String {
    let mut tables: Vec<&Permission> = grid.iter().filter(|table| table.crud.any()).collect();
    tables.sort_by_key(|table| &table.resource_key);
    tables
        .into_iter()
        .map(|table| {
            let mut columns: Vec<&ColumnRight> = table.columns.iter().filter(|c| c.any()).collect();
            columns.sort_by_key(|column| &column.column_name);
            let mut parts = vec![names(&Crud::ALL, |right| table.crud.has(right))];
            parts.extend(columns.into_iter().map(|column| {
                let rights = names(&ColumnRight::RIGHTS, |right| column.has(right));
                format!("{}: {rights}", column.column_name)
            }));
            format!("{} ({})", table.resource_key, parts.join("; "))
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The rights an admin may hold on the groups: create, and act on those he
/// answers for. A full right would open the other admins' groups and the
/// director's: never set, whoever ticks it.
pub(crate) const ADMIN_GROUP_RIGHTS: [Crud; 4] = [
    Crud::Create,
    Crud::ReadOwn,
    Crud::UpdateOwn,
    Crud::DeleteOwn,
];

/// Whether `grant` keeps to `ADMIN_GROUP_RIGHTS` on the groups' table.
fn keeps_group_floor(grant: &Permission) -> bool {
    grant.resource_key != resource_key::GROUPS
        || !(grant.crud.can_read || grant.crud.can_update || grant.crud.can_delete)
}

/// May `actor` set `target`'s grid: a director or the superuser, on an
/// admin, never on themselves. The target's rank is read here, in the write's
/// transaction for `set_admin_rights`.
pub(crate) fn may_set(actor: &CurrentUser, target: &user::Model) -> Result<(), Refusal> {
    if actor.rank < Rank::Director || target.id == actor.id {
        return Err(Refusal::new(RefusalReason::RankTooLow));
    }
    if Rank::from(target) != Rank::Admin {
        return Err(Refusal::new(RefusalReason::NotFound));
    }
    Ok(())
}

/// Replaces `target`'s whole grid with `grants`, as `actor`, with a history
/// row of the grid before and after; the groups `target` answers for are cut
/// down to it. A table without any table right keeps
/// no row: its column rows would open nothing (table right AND column
/// right). The caller has checked every key and column against the admin's
/// models: `grants` names nothing else.
pub(crate) async fn set_admin_rights(
    actor: &CurrentUser,
    target: Pk,
    grants: &[Permission],
    db: &ADb,
) -> Result<(), GateError> {
    let txn = db.begin().await?;
    let Some(account) = user::Entity::find_by_id(copy_pk(&target)).one(&txn).await? else {
        return Err(RefusalReason::NotFound.into());
    };
    may_set(actor, &account)?;
    if !grants.iter().all(keeps_group_floor) {
        return Err(RefusalReason::NoRight.into());
    }

    let own = RightsOwner::Account(copy_pk(&target));
    let before = own.grid(&txn).await?;
    let grid = what_opens(grants.iter().cloned());
    own.replace_grid(&txn, &grid).await?;

    // A right taken from the admin is taken from the groups he answers for,
    // in the same transaction. Stored, not only read through his grid: a
    // right given back to him later wakes no dormant row of theirs.
    let groups: Vec<i32> = group::Entity::find()
        .select_only()
        .column(group::Column::Id)
        .filter(group::Column::ManagerId.eq(copy_pk(&target)))
        .into_tuple()
        .all(&txn)
        .await?;
    cut_groups_to(&txn, &groups, &grid).await?;

    log_rights_change(
        &txn,
        actor,
        (resource_key::USERS, &target.to_string(), &account.username),
        &before,
        &grid,
    )
    .await?;
    Ok(txn.commit().await?)
}

/// May `actor` set group `group`'s rights: the superuser and a director on
/// any group; an admin on a group he answers for, when his grid lets him
/// update the groups.
pub(crate) fn may_set_group(actor: &CurrentUser, group: &group::Model) -> Result<(), Refusal> {
    if actor.rank >= Rank::Director {
        return Ok(());
    }
    let delegated = actor.rank == Rank::Admin
        && group.manager_id == actor.id
        && actor
            .rights
            .iter()
            .any(|p| p.resource_key == resource_key::GROUPS && p.crud.on_some_row(Crud::Update));
    if delegated {
        Ok(())
    } else {
        Err(Refusal::new(RefusalReason::NotFound))
    }
}

/// Whether `holder`'s grid holds every right `grant` ticks: an admin gives a
/// group only what he has himself, his full right covering an `_own` one.
fn covered(grant: &Permission, holder: &[Permission]) -> bool {
    if !grant.crud.any() && !grant.columns.iter().any(ColumnRight::any) {
        return true;
    }
    let Some(held) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
        return false;
    };
    let table = Crud::ALL
        .into_iter()
        .all(|right| !grant.crud.has(right) || held.crud.allows(right));
    // A column ticked without a table right is checked all the same.
    table
        && grant.columns.iter().filter(|c| c.any()).all(|column| {
            held.column(&column.column_name).is_some_and(|mine| {
                ColumnRight::RIGHTS
                    .into_iter()
                    .all(|right| !column.has(right) || mine.has(right))
            })
        })
}

/// Replaces group `group_id`'s whole grid with `grants`, as `actor`, with a
/// history row of the grid before and after. Never a framework table (the
/// base refuses it too); from an admin, only rights he holds himself,
/// refused whole otherwise.
pub(crate) async fn set_group_rights(
    actor: &CurrentUser,
    group_id: i32,
    grants: &[Permission],
    db: &ADb,
) -> Result<(), GateError> {
    let txn = db.begin().await?;
    let Some(group) = group::Entity::find_by_id(group_id).one(&txn).await? else {
        return Err(RefusalReason::NotFound.into());
    };
    may_set_group(actor, &group)?;
    let framework = grants
        .iter()
        .any(|g| resource_key::FRAMEWORK_KEYS.contains(&g.resource_key.as_str()));
    let beyond = actor.rank == Rank::Admin && !grants.iter().all(|g| covered(g, &actor.rights));
    if framework || beyond {
        return Err(RefusalReason::NoRight.into());
    }

    let own = RightsOwner::Group(group_id);
    let before = own.grid(&txn).await?;
    let grid = what_opens(grants.iter().cloned());
    own.replace_grid(&txn, &grid).await?;

    log_rights_change(
        &txn,
        actor,
        (resource_key::GROUPS, &group_id.to_string(), &group.name),
        &before,
        &grid,
    )
    .await?;
    Ok(txn.commit().await?)
}

/// Writes a change of rights in the history. `holder` is the account or the
/// group: its resource key, its id and its name.
pub(super) async fn log_rights_change(
    db: &impl ConnectionTrait,
    actor: &CurrentUser,
    (resource_key, object_pk, object_repr): (&str, &str, &str),
    before: &[Permission],
    after: &[Permission],
) -> Result<(), DbErr> {
    let summary = serde_json::json!({
        "rights": { "old": describe(before), "new": describe(after) }
    });
    log_action(
        db,
        ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key,
            object_pk,
            object_repr,
            action: "rights",
            summary: Some(summary.to_string()),
            batch_id: None,
        },
    )
    .await
}

#[cfg(test)]
#[path = "tests/rights_grid.rs"]
mod tests;

#[cfg(test)]
#[cfg(feature = "sqlite")]
#[path = "tests/rights_tests.rs"]
mod rights_tests;
