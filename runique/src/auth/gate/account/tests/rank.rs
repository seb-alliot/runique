use sea_orm::{ActiveModelTrait, PaginatorTrait, Set};

use super::*;
use crate::auth::{
    gate::test_support::fixtures::{as_rank, groups_db, manager, pk},
    history,
};

async fn rank_of(db: &ADb, n: u8) -> Rank {
    Rank::from(
        &user::Entity::find_by_id(pk(n))
            .one(db)
            .await
            .unwrap()
            .unwrap(),
    )
}

/// One row of the admin's (33) own grid.
async fn grid_row(db: &ADb) {
    group_rights::ActiveModel {
        group_id: Set(None),
        user_id: Set(Some(pk(33))),
        resource_key: Set("notes".into()),
        column_name: Set(String::new()),
        can_create: Set(false),
        can_read: Set(true),
        can_read_own: Set(false),
        can_update: Set(false),
        can_update_own: Set(false),
        can_delete: Set(false),
        can_delete_own: Set(false),
        ..Default::default()
    }
    .insert(db)
    .await
    .unwrap();
}

async fn grid_rows(db: &ADb) -> u64 {
    group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(pk(33)))
        .count(db)
        .await
        .unwrap()
}

/// Only from director up, never onto oneself nor nobody.
#[tokio::test]
async fn a_rank_is_given_from_director_up_to_others_only() {
    let db = groups_db(pk(30)).await;
    let admin = as_rank(33, Rank::Admin);
    assert!(
        set_rank(&admin, &[pk(31)], Rank::Member, &db)
            .await
            .is_err()
    );
    let director = as_rank(32, Rank::Director);
    assert!(set_rank(&director, &[], Rank::Member, &db).await.is_err());
    assert!(
        set_rank(&director, &[pk(32), pk(31)], Rank::Member, &db)
            .await
            .is_err()
    );
    assert_eq!(rank_of(&db, 31).await, Rank::Member);
    set_rank(&director, &[pk(31)], Rank::Admin, &db)
        .await
        .unwrap();
    assert_eq!(rank_of(&db, 31).await, Rank::Admin);
}

/// A rank kept is no loss: the groups stay, the admin's grid too. Losing
/// the admin rank takes both: the groups back, the grid gone.
#[tokio::test]
async fn only_a_lower_rank_takes_the_groups_and_the_grid() {
    let db = groups_db(pk(33)).await;
    grid_row(&db).await;
    let director = as_rank(32, Rank::Director);
    set_rank(&director, &[pk(33)], Rank::Admin, &db)
        .await
        .unwrap();
    assert_eq!(manager(&db).await, pk(33));
    assert_eq!(grid_rows(&db).await, 1);

    set_rank(&director, &[pk(33)], Rank::Member, &db)
        .await
        .unwrap();
    assert_eq!(manager(&db).await, pk(32));
    assert_eq!(grid_rows(&db).await, 0);
}

/// Admins never stay without an active director; without any admin, a
/// change needs none.
#[tokio::test]
async fn the_last_director_is_kept_only_while_admins_remain() {
    let db = groups_db(pk(30)).await;
    let su = as_rank(30, Rank::Superuser);
    // No admin, no director left: a member stays a member freely.
    set_rank(&su, &[pk(33), pk(32)], Rank::Member, &db)
        .await
        .unwrap();
    set_rank(&su, &[pk(31)], Rank::Member, &db).await.unwrap();
    // A first admin with no director above him: refused.
    assert!(set_rank(&su, &[pk(31)], Rank::Admin, &db).await.is_err());
    assert_eq!(rank_of(&db, 31).await, Rank::Member);
}

/// An inactive director is none: promoting one does not cover the admins.
#[tokio::test]
async fn an_inactive_director_does_not_count() {
    let db = groups_db(pk(30)).await;
    let su = as_rank(30, Rank::Superuser);
    user::Entity::update_many()
        .col_expr(Column::IsActive, Expr::value(false))
        .filter(Column::Id.is_in([pk(31), pk(32)]))
        .exec(&db)
        .await
        .unwrap();
    assert!(set_rank(&su, &[pk(31)], Rank::Director, &db).await.is_err());
    assert_eq!(rank_of(&db, 31).await, Rank::Member, "rolled back");
}

/// One account changed: one history row, no batch; several: one batch.
#[tokio::test]
async fn several_accounts_share_one_batch() {
    let db = groups_db(pk(30)).await;
    let director = as_rank(32, Rank::Director);
    set_rank(&director, &[pk(31)], Rank::Admin, &db)
        .await
        .unwrap();
    set_rank(&director, &[pk(31), pk(33)], Rank::Member, &db)
        .await
        .unwrap();
    let rows = history::Entity::find()
        .filter(history::Column::Action.eq("rank"))
        .all(&db)
        .await
        .unwrap();
    assert_eq!(rows.len(), 3);
    assert!(rows[0].batch_id.is_none());
    assert!(rows[1].batch_id.is_some() && rows[1].batch_id == rows[2].batch_id);
}
