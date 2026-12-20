//! An account's groups: the ones the actor manages it may join or leave.
//! Never a form field of the account: only this operation writes them.
use std::collections::HashSet;

use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QueryOrder, Set,
    TransactionTrait,
};

use super::{
    refusal::{Refusal, RefusalReason},
    rights_grid::may_set_group,
};
use crate::{
    auth::{
        constants::resource_key,
        current_user::CurrentUser,
        history::{ActionLog, log_action},
        permissions::{group, rank::Rang, user_groups},
        user,
    },
    schema::pk::{Pk, copy_pk},
    utils::aliases::ADb,
};

fn refused(reason: RefusalReason) -> DbErr {
    DbErr::Custom(Refusal::new(reason).message())
}

/// The groups `actor` manages, by name: every one for the superuser and a
/// dirigeant, those he answers for and may set for a delegated admin.
pub(crate) async fn managed_groups<C: ConnectionTrait>(
    actor: &CurrentUser,
    db: &C,
) -> Result<Vec<group::Model>, DbErr> {
    let query = group::Entity::find().order_by_asc(group::Column::Nom);
    let groups = if actor.rang >= Rang::Dirigeant {
        query.all(db).await?
    } else {
        query
            .filter(group::Column::ResponsableId.eq(copy_pk(&actor.id)))
            .all(db)
            .await?
    };
    Ok(groups
        .into_iter()
        .filter(|g| may_set_group(actor, g).is_ok())
        .collect())
}

/// Whether `actor` may set `target`'s groups: an account of a rank below
/// his, never his own.
pub(crate) fn may_set_memberships(actor: &CurrentUser, target: &user::Model) -> bool {
    target.id != actor.id && Rang::from(target) < actor.rang
}

/// Sets which of the groups `actor` manages `target` belongs to: `wanted`,
/// the others left as they were. Refused whole when `wanted` names a group
/// he doesn't manage, or puts an account with a rank in a group an admin
/// answers for (such a group holds site accounts only). One history row.
pub(crate) async fn set_memberships(
    actor: &CurrentUser,
    target: Pk,
    wanted: &[i32],
    db: &ADb,
) -> Result<(), DbErr> {
    let txn = db.begin().await?;
    let Some(account) = user::Entity::find_by_id(copy_pk(&target)).one(&txn).await? else {
        return Err(refused(RefusalReason::NotFound));
    };
    if !may_set_memberships(actor, &account) {
        return Err(refused(RefusalReason::NotFound));
    }
    let managed = managed_groups(actor, &txn).await?;
    let managed_ids: HashSet<i32> = managed.iter().map(|g| g.id).collect();
    let wanted: HashSet<i32> = wanted.iter().copied().collect();
    if !wanted.is_subset(&managed_ids) {
        return Err(refused(RefusalReason::NoRight));
    }
    if Rang::from(&account) != Rang::Lambda {
        let responsables: Vec<Pk> = managed
            .iter()
            .filter(|g| wanted.contains(&g.id))
            .map(|g| copy_pk(&g.responsable_id))
            .collect();
        let admin_answers = user::Entity::find()
            .filter(user::Column::Id.is_in(responsables))
            .filter(user::Column::IsAdmin.eq(true))
            .one(&txn)
            .await?
            .is_some();
        if admin_answers {
            return Err(refused(RefusalReason::NoRight));
        }
    }

    let current: HashSet<i32> = user_groups::Entity::find()
        .filter(user_groups::Column::UserId.eq(copy_pk(&target)))
        .filter(user_groups::Column::GroupeId.is_in(managed_ids.iter().copied()))
        .all(&txn)
        .await?
        .into_iter()
        .map(|m| m.groupe_id)
        .collect();
    let leaving: Vec<i32> = current.difference(&wanted).copied().collect();
    if !leaving.is_empty() {
        user_groups::Entity::delete_many()
            .filter(user_groups::Column::UserId.eq(copy_pk(&target)))
            .filter(user_groups::Column::GroupeId.is_in(leaving))
            .exec(&txn)
            .await?;
    }
    let joining: Vec<user_groups::ActiveModel> = wanted
        .difference(&current)
        .map(|id| user_groups::ActiveModel {
            user_id: Set(copy_pk(&target)),
            groupe_id: Set(*id),
        })
        .collect();
    if !joining.is_empty() {
        user_groups::Entity::insert_many(joining).exec(&txn).await?;
    }

    let names = |ids: &HashSet<i32>| {
        managed
            .iter()
            .filter(|g| ids.contains(&g.id))
            .map(|g| g.nom.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let summary = serde_json::json!({
        "groupes": { "old": names(&current), "new": names(&wanted) }
    });
    log_action(
        &txn,
        ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key: resource_key::USERS,
            object_pk: &target.to_string(),
            object_repr: &account.username,
            action: "groups",
            summary: Some(summary.to_string()),
            batch_id: None,
        },
    )
    .await?;
    txn.commit().await
}

#[cfg(test)]
#[cfg(feature = "sqlite")]
mod tests {
    use sea_orm::PaginatorTrait;

    use super::*;
    use crate::auth::gate::test_support::fixtures::{account, as_rank, groups_db, pk};

    const RANKS: [Rang; 4] = [Rang::Lambda, Rang::Admin, Rang::Dirigeant, Rang::Superuser];

    /// An account of a rank strictly below his own, never his own.
    #[test]
    fn an_actor_sets_the_groups_of_a_lower_rank_only() {
        for (a, actor_rank) in RANKS.into_iter().enumerate() {
            for (t, target_rank) in RANKS.into_iter().enumerate() {
                let actor = as_rank(40, actor_rank);
                let other = account(41, target_rank);
                assert_eq!(
                    may_set_memberships(&actor, &other),
                    t < a,
                    "{actor_rank:?} on {target_rank:?}"
                );
            }
        }
    }

    #[test]
    fn nobody_sets_his_own_groups_even_when_his_flags_read_lower() {
        for actor_rank in RANKS {
            for target_rank in RANKS {
                let actor = as_rank(40, actor_rank);
                let itself = account(40, target_rank);
                assert!(
                    !may_set_memberships(&actor, &itself),
                    "{actor_rank:?} reading as {target_rank:?}"
                );
            }
        }
    }

    #[test]
    fn the_rank_boundaries_in_words() {
        let may = |actor: Rang, target: Rang| {
            may_set_memberships(&as_rank(40, actor), &account(41, target))
        };
        assert!(may(Rang::Admin, Rang::Lambda));
        assert!(!may(Rang::Admin, Rang::Admin));
        assert!(!may(Rang::Admin, Rang::Dirigeant));
        assert!(may(Rang::Dirigeant, Rang::Admin));
        assert!(!may(Rang::Dirigeant, Rang::Dirigeant));
        assert!(!may(Rang::Dirigeant, Rang::Superuser));
        assert!(may(Rang::Superuser, Rang::Dirigeant));
        assert!(!may(Rang::Superuser, Rang::Superuser));
        assert!(!may(Rang::Lambda, Rang::Lambda));
    }

    async fn memberships(db: &ADb) -> u64 {
        user_groups::Entity::find().count(db).await.unwrap()
    }

    async fn member_of_group_one(db: &ADb, n: u8) -> bool {
        user_groups::Entity::find_by_id((pk(n), 1))
            .one(db)
            .await
            .unwrap()
            .is_some()
    }

    /// Group 1 answers to the dirigeant (32): the account (31) joins and
    /// leaves it, one history row each time.
    #[tokio::test]
    async fn the_groups_of_a_lower_account_are_set_and_unset() {
        let db = groups_db(pk(32)).await;
        let boss = as_rank(32, Rang::Dirigeant);
        set_memberships(&boss, pk(31), &[1], &db).await.unwrap();
        assert!(member_of_group_one(&db, 31).await);
        set_memberships(&boss, pk(31), &[], &db).await.unwrap();
        assert!(!member_of_group_one(&db, 31).await);
        let traces = crate::auth::history::Entity::find()
            .filter(crate::auth::history::Column::Action.eq("groups"))
            .count(&db)
            .await
            .unwrap();
        assert_eq!(traces, 2);
    }

    /// Refused whole: an equal or higher rank, one's own account, a missing
    /// one, a group not managed. Nothing is written.
    #[tokio::test]
    async fn a_refused_membership_writes_nothing() {
        let db = groups_db(pk(32)).await;
        let boss = as_rank(32, Rang::Dirigeant);
        assert!(
            set_memberships(&boss, pk(32), &[1], &db).await.is_err(),
            "his own account"
        );
        assert!(
            set_memberships(&boss, pk(30), &[1], &db).await.is_err(),
            "the superuser"
        );
        assert!(
            set_memberships(&boss, pk(99), &[1], &db).await.is_err(),
            "a missing account"
        );
        assert!(
            set_memberships(&boss, pk(31), &[1, 2], &db).await.is_err(),
            "a group that is not his"
        );
        let admin = as_rank(33, Rang::Admin);
        assert!(
            set_memberships(&admin, pk(31), &[1], &db).await.is_err(),
            "an admin, no right"
        );
        assert!(
            set_memberships(&admin, pk(33), &[1], &db).await.is_err(),
            "an admin on himself"
        );
        assert!(
            set_memberships(&admin, pk(32), &[1], &db).await.is_err(),
            "an admin on a dirigeant"
        );
        assert_eq!(memberships(&db).await, 0);
    }

    /// A dirigeant under the superuser: the group is set, the dirigeant's own
    /// rank being strictly lower.
    #[tokio::test]
    async fn the_superuser_sets_a_dirigeants_groups_and_a_peer_may_not() {
        let db = groups_db(pk(30)).await;
        let su = as_rank(30, Rang::Superuser);
        set_memberships(&su, pk(32), &[1], &db).await.unwrap();
        assert!(member_of_group_one(&db, 32).await);
        assert!(set_memberships(&su, pk(30), &[1], &db).await.is_err());
        assert!(!member_of_group_one(&db, 30).await);
    }

    /// A group an admin answers for holds site accounts only.
    #[tokio::test]
    async fn an_admins_group_takes_no_ranked_account() {
        let db = groups_db(pk(33)).await;
        let boss = as_rank(32, Rang::Dirigeant);
        assert!(
            set_memberships(&boss, pk(31), &[1], &db).await.is_ok(),
            "a lambda"
        );
        let su = as_rank(30, Rang::Superuser);
        assert!(
            set_memberships(&su, pk(32), &[1], &db).await.is_err(),
            "a dirigeant"
        );
        assert!(!member_of_group_one(&db, 32).await);
    }
}
