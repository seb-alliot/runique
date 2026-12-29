//! An admin's own rights: the grid a dirigeant (or the superuser) ticks for
//! him, table by table and column by column. Never set from a form field of
//! the account: only this operation writes them.
use std::collections::BTreeMap;

use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect, Set,
    TransactionTrait,
};

use crate::auth::gate::decision::refusal::{Refusal, RefusalReason};
use crate::{
    aliases::ADb,
    auth::{
        constants::resource_key,
        history::{ActionLog, insert_rows, log_action},
        permissions::{
            Permission, group, group_rights, group_rows_within, rank::Rang, rights::Crud,
        },
        user::{self, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
};

/// The table rights of one row: create, read, read_own, update, update_own,
/// delete, delete_own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TableRights {
    pub create: bool,
    pub read: bool,
    pub read_own: bool,
    pub update: bool,
    pub update_own: bool,
    pub delete: bool,
    pub delete_own: bool,
}

impl TableRights {
    fn any(&self) -> bool {
        !self.names().is_empty()
    }

    /// The ticked rights, in the grid's order.
    fn names(&self) -> Vec<&'static str> {
        Crud::ALL
            .into_iter()
            .filter(|right| self.has(*right))
            .map(Crud::name)
            .collect()
    }

    fn has(&self, right: Crud) -> bool {
        match right {
            Crud::Create => self.create,
            Crud::Read => self.read,
            Crud::ReadOwn => self.read_own,
            Crud::Update => self.update,
            Crud::UpdateOwn => self.update_own,
            Crud::Delete => self.delete,
            Crud::DeleteOwn => self.delete_own,
        }
    }

    /// The rights for which `ticked` is true.
    pub(crate) fn ticked_by(mut ticked: impl FnMut(Crud) -> bool) -> Self {
        Self {
            create: ticked(Crud::Create),
            read: ticked(Crud::Read),
            read_own: ticked(Crud::ReadOwn),
            update: ticked(Crud::Update),
            update_own: ticked(Crud::UpdateOwn),
            delete: ticked(Crud::Delete),
            delete_own: ticked(Crud::DeleteOwn),
        }
    }
}

/// What a column may: read, create, update.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ColumnGrant {
    pub column: String,
    pub read: bool,
    pub create: bool,
    pub update: bool,
}

/// One table of the grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TableGrant {
    pub resource_key: String,
    pub table: TableRights,
    pub columns: Vec<ColumnGrant>,
}

impl ColumnGrant {
    /// The ticked rights, in the grid's order.
    fn names(&self) -> Vec<&'static str> {
        [
            (self.read, "read"),
            (self.create, "create"),
            (self.update, "update"),
        ]
        .into_iter()
        .filter_map(|(ticked, name)| ticked.then_some(name))
        .collect()
    }
}

/// The grid as it is stored: a table's row, then its columns' rows.
pub(in crate::auth::gate) fn from_rows(rows: &[group_rights::Model]) -> Vec<TableGrant> {
    let mut tables: BTreeMap<&str, TableGrant> = Default::default();
    for row in rows {
        let table = tables
            .entry(row.resource_key.as_str())
            .or_insert_with(|| TableGrant {
                resource_key: row.resource_key.clone(),
                ..Default::default()
            });
        if row.colonne.is_empty() {
            table.table = TableRights::ticked_by(|right| row.has(right));
        } else {
            table.columns.push(ColumnGrant {
                column: row.colonne.clone(),
                read: row.can_read,
                create: row.can_create,
                update: row.can_update,
            });
        }
    }
    tables.into_values().collect()
}

/// `grants` as the history shows them, tables and columns sorted so the old
/// grid and the new one compare: `notes (create, read; title: read)`. Only
/// what opens something: a table without a table right, a column without a
/// right, aren't written either.
pub(in crate::auth::gate) fn describe(grants: &[TableGrant]) -> String {
    let mut tables: Vec<&TableGrant> = grants.iter().filter(|g| g.table.any()).collect();
    tables.sort_by(|a, b| a.resource_key.cmp(&b.resource_key));
    tables
        .into_iter()
        .map(|grant| {
            let mut columns: Vec<&ColumnGrant> = grant
                .columns
                .iter()
                .filter(|c| !c.names().is_empty())
                .collect();
            columns.sort_by(|a, b| a.column.cmp(&b.column));
            let mut parts = vec![grant.table.names().join(", ")];
            parts.extend(
                columns
                    .into_iter()
                    .map(|c| format!("{}: {}", c.column, c.names().join(", "))),
            );
            format!("{} ({})", grant.resource_key, parts.join("; "))
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The rights an admin may hold on the groups: create, and act on those he
/// answers for. A full right would open the other admins' groups and the
/// dirigeant's: never set, whoever ticks it.
pub(crate) const ADMIN_GROUP_RIGHTS: [Crud; 4] = [
    Crud::Create,
    Crud::ReadOwn,
    Crud::UpdateOwn,
    Crud::DeleteOwn,
];

/// Whether `grant` keeps to `ADMIN_GROUP_RIGHTS` on the groups' table.
fn keeps_group_floor(grant: &TableGrant) -> bool {
    grant.resource_key != resource_key::GROUPES
        || !(grant.table.read || grant.table.update || grant.table.delete)
}

fn refused(reason: RefusalReason) -> DbErr {
    DbErr::Custom(Refusal::new(reason).message())
}

/// May `actor` set `target`'s grid: a dirigeant or the superuser, on an
/// admin, never on themselves. The target's rank is read here, in the write's
/// transaction for `set_admin_rights`.
pub(crate) fn may_set(actor: &CurrentUser, target: &user::Model) -> Result<(), DbErr> {
    if actor.rang < Rang::Dirigeant || target.id == actor.id {
        return Err(refused(RefusalReason::RankTooLow));
    }
    if Rang::from(target) != Rang::Admin {
        return Err(refused(RefusalReason::NotFound));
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
    grants: &[TableGrant],
    db: &ADb,
) -> Result<(), DbErr> {
    let txn = db.begin().await?;
    let Some(account) = user::Entity::find_by_id(copy_pk(&target)).one(&txn).await? else {
        return Err(refused(RefusalReason::NotFound));
    };
    may_set(actor, &account)?;
    if !grants.iter().all(keeps_group_floor) {
        return Err(refused(RefusalReason::NoRight));
    }

    let before = group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(copy_pk(&target)))
        .all(&txn)
        .await?;
    group_rights::Entity::delete_many()
        .filter(group_rights::Column::UserId.eq(copy_pk(&target)))
        .exec(&txn)
        .await?;
    let rows = grant_rows(grants, None, Some(copy_pk(&target)));
    insert_rows(&txn, rows).await?;

    // A right taken from the admin is taken from the groups he answers for,
    // in the same transaction. Stored, not only read through his grid: a
    // right given back to him later wakes no dormant row of theirs.
    let groups: Vec<i32> = group::Entity::find()
        .select_only()
        .column(group::Column::Id)
        .filter(group::Column::ResponsableId.eq(copy_pk(&target)))
        .into_tuple()
        .all(&txn)
        .await?;
    if !groups.is_empty() {
        let grid = group_rights::Entity::find()
            .filter(group_rights::Column::UserId.eq(copy_pk(&target)))
            .all(&txn)
            .await?;
        let rows = group_rights::Entity::find()
            .filter(group_rights::Column::GroupeId.is_in(groups.iter().copied()))
            .all(&txn)
            .await?;
        group_rights::Entity::delete_many()
            .filter(group_rights::Column::GroupeId.is_in(groups.iter().copied()))
            .exec(&txn)
            .await?;
        for id in groups {
            let own = rows.iter().filter(|r| r.groupe_id == Some(id));
            insert_rows(&txn, group_rows_within(id, own, &grid)).await?;
        }
    }

    log_rights_change(
        &txn,
        actor,
        (resource_key::USERS, &target.to_string(), &account.username),
        &before,
        grants,
    )
    .await?;
    txn.commit().await
}

/// May `actor` set group `group`'s rights: the superuser and a dirigeant on
/// any group; an admin on a group he answers for, when his grid lets him
/// update the groups.
pub(crate) fn may_set_group(actor: &CurrentUser, group: &group::Model) -> Result<(), DbErr> {
    if actor.rang >= Rang::Dirigeant {
        return Ok(());
    }
    let delegated = actor.rang == Rang::Admin
        && group.responsable_id == actor.id
        && actor
            .droits
            .iter()
            .any(|p| p.resource_key == resource_key::GROUPES && (p.can_update || p.can_update_own));
    if delegated {
        Ok(())
    } else {
        Err(refused(RefusalReason::NotFound))
    }
}

/// Whether `holder`'s grid holds every right `grant` ticks: an admin gives a
/// group only what he has himself, his full right covering an `_own` one.
fn covered(grant: &TableGrant, holder: &[Permission]) -> bool {
    let columns_ticked = grant.columns.iter().any(|c| c.read || c.create || c.update);
    if !grant.table.any() && !columns_ticked {
        return true;
    }
    let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
        return false;
    };
    let table = Crud::ALL
        .into_iter()
        .all(|right| !grant.table.has(right) || h.allows(right));
    table
        && grant.columns.iter().all(|c| {
            (!c.read && !c.create && !c.update)
                || h.colonnes
                    .iter()
                    .find(|hc| hc.colonne == c.column)
                    .is_some_and(|hc| {
                        (!c.read || hc.can_read)
                            && (!c.create || hc.can_create)
                            && (!c.update || hc.can_update)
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
    grants: &[TableGrant],
    db: &ADb,
) -> Result<(), DbErr> {
    let txn = db.begin().await?;
    let Some(group) = group::Entity::find_by_id(group_id).one(&txn).await? else {
        return Err(refused(RefusalReason::NotFound));
    };
    may_set_group(actor, &group)?;
    let framework = grants
        .iter()
        .any(|g| resource_key::FRAMEWORK_KEYS.contains(&g.resource_key.as_str()));
    let beyond = actor.rang == Rang::Admin && !grants.iter().all(|g| covered(g, &actor.droits));
    if framework || beyond {
        return Err(refused(RefusalReason::NoRight));
    }

    let before = group_rights::Entity::find()
        .filter(group_rights::Column::GroupeId.eq(group_id))
        .all(&txn)
        .await?;
    group_rights::Entity::delete_many()
        .filter(group_rights::Column::GroupeId.eq(group_id))
        .exec(&txn)
        .await?;
    let rows = grant_rows(grants, Some(group_id), None);
    insert_rows(&txn, rows).await?;

    log_rights_change(
        &txn,
        actor,
        (resource_key::GROUPES, &group_id.to_string(), &group.nom),
        &before,
        grants,
    )
    .await?;
    txn.commit().await
}

/// Writes a change of rights in the history. `holder` is the account or the
/// group: its resource key, its id and its name.
async fn log_rights_change(
    db: &impl ConnectionTrait,
    actor: &CurrentUser,
    (resource_key, object_pk, object_repr): (&str, &str, &str),
    before: &[group_rights::Model],
    grants: &[TableGrant],
) -> Result<(), DbErr> {
    let summary = serde_json::json!({
        "droits": { "old": describe(&from_rows(before)), "new": describe(grants) }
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

/// The rows of `grants` for one holder, a group or an account: a table's row
/// when it has a table right, then its columns that have one.
fn grant_rows(
    grants: &[TableGrant],
    groupe_id: Option<i32>,
    user_id: Option<Pk>,
) -> Vec<group_rights::ActiveModel> {
    let mut rows = Vec::new();
    for grant in grants.iter().filter(|g| g.table.any()) {
        let t = grant.table;
        rows.push(group_rights::ActiveModel {
            groupe_id: Set(groupe_id),
            user_id: Set(user_id.as_ref().map(copy_pk)),
            resource_key: Set(grant.resource_key.clone()),
            colonne: Set(String::new()),
            can_create: Set(t.create),
            can_read: Set(t.read),
            can_read_own: Set(t.read_own),
            can_update: Set(t.update),
            can_update_own: Set(t.update_own),
            can_delete: Set(t.delete),
            can_delete_own: Set(t.delete_own),
            ..Default::default()
        });
        for col in grant
            .columns
            .iter()
            .filter(|c| c.read || c.create || c.update)
        {
            rows.push(group_rights::ActiveModel {
                groupe_id: Set(groupe_id),
                user_id: Set(user_id.as_ref().map(copy_pk)),
                resource_key: Set(grant.resource_key.clone()),
                colonne: Set(col.column.clone()),
                can_create: Set(col.create),
                can_read: Set(col.read),
                can_read_own: Set(false),
                can_update: Set(col.update),
                can_update_own: Set(false),
                can_delete: Set(false),
                can_delete_own: Set(false),
                ..Default::default()
            });
        }
    }
    rows
}

#[cfg(test)]
#[path = "tests/rights_grid.rs"]
mod tests;

#[cfg(test)]
#[cfg(feature = "sqlite")]
#[path = "tests/rights_tests.rs"]
mod rights_tests;
