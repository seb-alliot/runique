//! The groups and the rights of an account, read from the database.
use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, JoinType, QueryFilter,
    QuerySelect, RelationTrait,
};

use super::{
    group, group_rights,
    permission::{Permission, assemble},
    user_groups,
};
use crate::{
    auth::{
        permissions::rank::Rank,
        user::{self, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
};

/// Group (includes its permissions per resource).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Group {
    // Always INTEGER, whatever `Pk` is (big-pk/pk-uuid) — see
    // group.rs::Model::id / table_runique/eihwaz_groups.rs::create_eihwaz_groups_table.
    pub id: i32,
    pub name: String,
    pub is_staff: bool,
    pub permissions: Vec<Permission>,
}

// ─────────────────────────────────────────────────────────────────────────────
// DB loading functions — called at login
// ─────────────────────────────────────────────────────────────────────────────

/// Deletes rights whose `resource_key` no longer maps to a registered admin
/// resource, closing the referential-integrity gap of the soft `resource_key`
/// string (it points at a code-registry key, not a DB table, so the DB can't
/// enforce it). Without this, a resource removed then replaced by a different one
/// **reusing the same key** would silently inherit the old group's grants, a
/// stealthy privilege escalation. Resources are static per process, so running
/// this once at boot fully closes the window. Returns the number of pruned rows.
///
/// `valid_keys` empty → no-op (never prune everything on a mis-wired registry).
pub async fn delete_rights_of_removed_resources<C: ConnectionTrait>(
    db: &C,
    valid_keys: &[&str],
) -> Result<u64, DbErr> {
    if valid_keys.is_empty() {
        return Ok(0);
    }
    let res = group_rights::Entity::delete_many()
        .filter(
            group_rights::Column::ResourceKey.is_not_in(valid_keys.iter().map(|k| k.to_string())),
        )
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}

/// Loads a user's groups with their effective permissions in two queries,
/// whatever the number of groups. Only an active group whose manager is
/// active and admin at least is loaded: any other gives nothing, neither
/// rights, nor Prisme role, nor staff access. An admin manager caps his
/// groups to his own grid, read at each request; a director or superuser
/// leaves them whole. A database error grants nothing (no group) and is
/// traced, never swallowed silently.
pub async fn load_user_groups<C: ConnectionTrait>(db: &C, user_id: Pk) -> Vec<Group> {
    groups_and_grid(db, user_id, false).await.0
}

/// A group as [`active_groups`] reads it: its id, name and staff access, then
/// its manager and the three flags of their rank.
type GroupRow = (i32, String, bool, Pk, bool, bool, bool);

/// The active groups of the account whose manager is active and admin at
/// least.
async fn active_groups<C: ConnectionTrait>(db: &C, user_id: &Pk) -> Result<Vec<GroupRow>, DbErr> {
    group::Entity::find()
        .select_only()
        .column(group::Column::Id)
        .column(group::Column::Name)
        .column(group::Column::IsStaff)
        .column(group::Column::ManagerId)
        .column(user::Column::IsSuperuser)
        .column(user::Column::IsDirector)
        .column(user::Column::IsAdmin)
        .join(JoinType::InnerJoin, group::Relation::UsersGroups.def())
        .join(JoinType::InnerJoin, group::Relation::Manager.def())
        .filter(user_groups::Column::UserId.eq(copy_pk(user_id)))
        .filter(group::Column::IsActive.eq(true))
        .filter(user::Column::IsActive.eq(true))
        .filter(
            Condition::any()
                .add(user::Column::IsSuperuser.eq(true))
                .add(user::Column::IsDirector.eq(true))
                .add(user::Column::IsAdmin.eq(true)),
        )
        .into_tuple()
        .all(db)
        .await
}

/// The groups of [`load_user_groups`] and, `with_grid`, the account's own grid
/// ([`load_account_rights`]): the rights of both are rows of one table, read
/// together.
async fn groups_and_grid<C: ConnectionTrait>(
    db: &C,
    user_id: Pk,
    with_grid: bool,
) -> (Vec<Group>, Vec<Permission>) {
    let rows = match active_groups(db, &user_id).await {
        Ok(rows) => rows,
        Err(e) => {
            crate::log::auth::rights_not_loaded(
                &user_id,
                &e,
                crate::translation::t(runique_i18n::keys::framework::auth::label::LOADING_GROUPS),
            );
            Vec::new()
        }
    };
    if rows.is_empty() {
        let grid = match with_grid {
            true => load_account_rights(db, user_id).await,
            false => Vec::new(),
        };
        return (Vec::new(), grid);
    }

    let holders = rows
        .iter()
        .filter(|r| Rank::of(r.4, r.5, r.6) == Rank::Admin)
        .map(|r| copy_pk(&r.3))
        .chain(with_grid.then(|| copy_pk(&user_id)));
    let rights = match group_rights::Entity::find()
        .filter(
            Condition::any()
                .add(group_rights::Column::GroupId.is_in(rows.iter().map(|r| r.0)))
                .add(group_rights::Column::UserId.is_in(holders)),
        )
        .all(db)
        .await
    {
        Ok(rights) => rights,
        Err(e) => {
            crate::log::auth::rights_not_loaded(
                &user_id,
                &e,
                crate::translation::t(runique_i18n::keys::framework::auth::label::LOADING_RIGHTS),
            );
            return (Vec::new(), Vec::new());
        }
    };

    let grid_of = |account: &Pk| {
        assemble(
            rights
                .iter()
                .filter(|m| m.user_id.as_ref() == Some(account)),
        )
    };
    let own_grid = match with_grid {
        true => grid_of(&user_id),
        false => Vec::new(),
    };
    let groups = rows
        .into_iter()
        .map(|(id, name, is_staff, manager, su, di, ad)| {
            let mut permissions = assemble(rights.iter().filter(|m| m.group_id == Some(id)));
            if Rank::of(su, di, ad) == Rank::Admin {
                let grid = grid_of(&manager);
                permissions = permissions
                    .iter()
                    .filter_map(|p| {
                        let h = grid.iter().find(|h| h.resource_key == p.resource_key)?;
                        Some(p.within(h))
                    })
                    .collect();
            }
            Group {
                id,
                name,
                is_staff,
                permissions,
            }
        })
        .collect();
    (groups, own_grid)
}

/// Loads what [`rights_on`](crate::auth::user::current_user::CurrentUser::rights_on)
/// reads, by the rank: the groups for everyone (a member's rights, the staff
/// summary, Prisme's roles), the account's own grid for an admin. The one
/// loader of the admin and of the developer's views alike.
pub async fn load_rights<C: ConnectionTrait>(db: &C, user: &mut CurrentUser) {
    let with_grid = user.rank == Rank::Admin;
    (user.groups, user.rights) = groups_and_grid(db, copy_pk(&user.id), with_grid).await;
}

/// Loads an admin account's own rights (its `user_id` rows, table and
/// columns), set by the director. One query, admins only. A database error
/// grants nothing and is traced, never swallowed.
pub async fn load_account_rights<C: ConnectionTrait>(db: &C, user_id: Pk) -> Vec<Permission> {
    match group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(copy_pk(&user_id)))
        .all(db)
        .await
    {
        Ok(rows) => assemble(&rows),
        Err(e) => {
            crate::log::auth::account_rights_not_loaded(&user_id, &e);
            Vec::new()
        }
    }
}

#[cfg(test)]
#[path = "tests/load.rs"]
mod tests;
