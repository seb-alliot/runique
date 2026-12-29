use sea_orm::PaginatorTrait;

use super::*;
use crate::auth::gate::test_support::fixtures::{account, as_rank, groups_db, pk};

const RANKS: [Rank; 4] = [Rank::Member, Rank::Admin, Rank::Director, Rank::Superuser];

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
    let may =
        |actor: Rank, target: Rank| may_set_memberships(&as_rank(40, actor), &account(41, target));
    assert!(may(Rank::Admin, Rank::Member));
    assert!(!may(Rank::Admin, Rank::Admin));
    assert!(!may(Rank::Admin, Rank::Director));
    assert!(may(Rank::Director, Rank::Admin));
    assert!(!may(Rank::Director, Rank::Director));
    assert!(!may(Rank::Director, Rank::Superuser));
    assert!(may(Rank::Superuser, Rank::Director));
    assert!(!may(Rank::Superuser, Rank::Superuser));
    assert!(!may(Rank::Member, Rank::Member));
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

/// Group 1 answers to the director (32): the account (31) joins and
/// leaves it, one history row each time.
#[tokio::test]
async fn the_groups_of_a_lower_account_are_set_and_unset() {
    let db = groups_db(pk(32)).await;
    let boss = as_rank(32, Rank::Director);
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
    let boss = as_rank(32, Rank::Director);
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
    let admin = as_rank(33, Rank::Admin);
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
        "an admin on a director"
    );
    assert_eq!(memberships(&db).await, 0);
}

/// A director under the superuser: the group is set, the director's own
/// rank being strictly lower.
#[tokio::test]
async fn the_superuser_sets_a_directors_groups_and_a_peer_may_not() {
    let db = groups_db(pk(30)).await;
    let su = as_rank(30, Rank::Superuser);
    set_memberships(&su, pk(32), &[1], &db).await.unwrap();
    assert!(member_of_group_one(&db, 32).await);
    assert!(set_memberships(&su, pk(30), &[1], &db).await.is_err());
    assert!(!member_of_group_one(&db, 30).await);
}

/// A group an admin answers for holds site accounts only.
#[tokio::test]
async fn an_admins_group_takes_no_ranked_account() {
    let db = groups_db(pk(33)).await;
    let boss = as_rank(32, Rank::Director);
    assert!(
        set_memberships(&boss, pk(31), &[1], &db).await.is_ok(),
        "a member"
    );
    let su = as_rank(30, Rank::Superuser);
    assert!(
        set_memberships(&su, pk(32), &[1], &db).await.is_err(),
        "a director"
    );
    assert!(!member_of_group_one(&db, 32).await);
}
