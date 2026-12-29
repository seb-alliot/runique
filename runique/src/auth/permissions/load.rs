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
        permissions::rank::Rang,
        user::{self, current_user::CurrentUser},
    },
    schema::pk_type::{Pk, copy_pk},
};

/// Group (includes its permissions per resource).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Groupe {
    // Always INTEGER, whatever `Pk` is (big-pk/pk-uuid) — see
    // group.rs::Model::id / table_runique/eihwaz_groupes.rs::create_eihwaz_groupes_table.
    pub id: i32,
    pub nom: String,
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
pub async fn prune_orphan_droits<C: ConnectionTrait>(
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
/// whatever the number of groups. Only an active group whose responsable is
/// active and admin at least is loaded: any other gives nothing, neither
/// rights, nor Prisme role, nor staff access. An admin responsable caps his
/// groups to his own grid, read at each request; a dirigeant or superuser
/// leaves them whole. A database error grants nothing (no group) and is
/// traced, never swallowed silently.
pub async fn pull_groupes_db<C: ConnectionTrait>(db: &C, user_id: Pk) -> Vec<Groupe> {
    let trace_err = |what: &str, e: &DbErr| {
        tracing::error!(user_id = %user_id, error = %e, "{}", crate::translation::tf(runique_i18n::keys::framework::auth::log::FAILED_NO_RIGHTS_GRANTED_REQUEST, &[what]));
    };
    let rows: Vec<(i32, String, bool, Pk, bool, bool, bool)> = match group::Entity::find()
        .select_only()
        .column(group::Column::Id)
        .column(group::Column::Nom)
        .column(group::Column::IsStaff)
        .column(group::Column::ResponsableId)
        .column(user::Column::IsSuperuser)
        .column(user::Column::IsDirigeant)
        .column(user::Column::IsAdmin)
        .join(JoinType::InnerJoin, group::Relation::UsersGroupes.def())
        .join(JoinType::InnerJoin, group::Relation::Responsable.def())
        .filter(user_groups::Column::UserId.eq(copy_pk(&user_id)))
        .filter(group::Column::IsActive.eq(true))
        .filter(user::Column::IsActive.eq(true))
        .filter(
            Condition::any()
                .add(user::Column::IsSuperuser.eq(true))
                .add(user::Column::IsDirigeant.eq(true))
                .add(user::Column::IsAdmin.eq(true)),
        )
        .into_tuple()
        .all(db)
        .await
    {
        Ok(rows) => rows,
        Err(e) => {
            trace_err(
                &crate::translation::t(runique_i18n::keys::framework::auth::label::LOADING_GROUPS),
                &e,
            );
            return Vec::new();
        }
    };
    if rows.is_empty() {
        return Vec::new();
    }

    let admins = rows
        .iter()
        .filter(|r| Rang::of(r.4, r.5, r.6) == Rang::Admin)
        .map(|r| copy_pk(&r.3));
    let droits = match group_rights::Entity::find()
        .filter(
            Condition::any()
                .add(group_rights::Column::GroupeId.is_in(rows.iter().map(|r| r.0)))
                .add(group_rights::Column::UserId.is_in(admins)),
        )
        .all(db)
        .await
    {
        Ok(droits) => droits,
        Err(e) => {
            trace_err(
                &crate::translation::t(runique_i18n::keys::framework::auth::label::LOADING_RIGHTS),
                &e,
            );
            return Vec::new();
        }
    };

    rows.into_iter()
        .map(|(id, nom, is_staff, responsable, su, di, ad)| {
            let mut permissions = assemble(droits.iter().filter(|m| m.groupe_id == Some(id)));
            if Rang::of(su, di, ad) == Rang::Admin {
                let grid = assemble(
                    droits
                        .iter()
                        .filter(|m| m.user_id.as_ref() == Some(&responsable)),
                );
                permissions = permissions
                    .iter()
                    .filter_map(|p| {
                        let h = grid.iter().find(|h| h.resource_key == p.resource_key)?;
                        Some(p.within(h))
                    })
                    .collect();
            }
            Groupe {
                id,
                nom,
                is_staff,
                permissions,
            }
        })
        .collect()
}

/// Loads what [`rights_on`](crate::auth::user::current_user::CurrentUser::rights_on)
/// reads, by the rank: the groups for everyone (a lambda's rights, the staff
/// summary, Prisme's roles), the account's own grid for an admin. The one
/// loader of the admin and of the developer's views alike.
pub async fn load_rights<C: ConnectionTrait>(db: &C, user: &mut CurrentUser) {
    user.groupes = pull_groupes_db(db, copy_pk(&user.id)).await;
    user.droits = if user.rang == crate::auth::permissions::rank::Rang::Admin {
        pull_droits_compte(db, copy_pk(&user.id)).await
    } else {
        Vec::new()
    };
}

/// Loads an admin account's own rights (its `user_id` rows, table and
/// columns), set by the dirigeant. One query, admins only. A database error
/// grants nothing and is traced, never swallowed.
pub async fn pull_droits_compte<C: ConnectionTrait>(db: &C, user_id: Pk) -> Vec<Permission> {
    match group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(copy_pk(&user_id)))
        .all(db)
        .await
    {
        Ok(rows) => assemble(&rows),
        Err(e) => {
            tracing::error!(user_id = %user_id, error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::LOADING_ACCOUNT_RIGHTS_FAILED_NO_RIGHTS));
            Vec::new()
        }
    }
}

#[cfg(test)]
#[path = "tests/load.rs"]
mod tests;
