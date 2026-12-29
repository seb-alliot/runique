use sea_orm::Set;

use super::*;
use crate::{
    aliases::ADb,
    auth::{
        gate::{
            decision::check::{GateCtx, authorize_create, authorize_row},
            test_support::fixtures::{db, note, pk, staff},
        },
        user,
    },
};

async fn owner_of(db: &ADb, id: i32) -> Option<Option<crate::schema::pk_type::Pk>> {
    note::Entity::find_by_id(id)
        .one(&**db)
        .await
        .unwrap()
        .map(|n| n.owner_id)
}

async fn reassign(db: &ADb, id: i32, owner: crate::schema::pk_type::Pk) {
    note::ActiveModel {
        id: Set(id),
        owner_id: Set(Some(owner)),
    }
    .update(&**db)
    .await
    .unwrap();
}

fn new_owner(owner: crate::schema::pk_type::Pk) -> note::ActiveModel {
    note::ActiveModel {
        owner_id: Set(Some(owner)),
        ..Default::default()
    }
}

#[tokio::test]
async fn an_own_update_lands_while_the_row_is_still_the_users() {
    let db = db().await;
    let owner = staff(
        pk(10),
        "notes",
        [false, false, false, false, false, true, false],
    );
    let ctx = GateCtx {
        db: &db,
        user: &owner,
    };
    let proof = authorize_row::<Update, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    update(proof, new_owner(pk(10)), &db).await.unwrap();
    assert_eq!(owner_of(&db, 1).await, Some(Some(pk(10))));
}

#[tokio::test]
async fn an_own_update_is_refused_if_the_row_changed_owner_in_between() {
    let db = db().await;
    let owner = staff(
        pk(10),
        "notes",
        [false, false, false, false, false, true, false],
    );
    let ctx = GateCtx {
        db: &db,
        user: &owner,
    };
    let proof = authorize_row::<Update, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    reassign(&db, 1, pk(20)).await;
    assert!(update(proof, new_owner(pk(10)), &db).await.is_err());
    assert_eq!(
        owner_of(&db, 1).await,
        Some(Some(pk(20))),
        "nothing written"
    );
}

#[tokio::test]
async fn an_own_delete_is_refused_if_the_row_changed_owner_in_between() {
    let db = db().await;
    let owner = staff(
        pk(10),
        "notes",
        [false, false, false, false, false, false, true],
    );
    let ctx = GateCtx {
        db: &db,
        user: &owner,
    };
    let proof = authorize_row::<Delete, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    reassign(&db, 1, pk(20)).await;
    assert!(delete(proof, &db).await.is_err());
    assert!(owner_of(&db, 1).await.is_some(), "row kept");

    let proof = authorize_row::<Delete, note::Entity>(&ctx, 1).await;
    assert!(proof.is_err(), "no longer the user's");
}

const OWN_UPDATE: [bool; 7] = [false, false, false, false, false, true, false];
const FULL_UPDATE: [bool; 7] = [false, false, false, true, false, false, false];

/// A write that sets no column of the row replays the proof's conditions:
/// the row still the user's, it goes; the row gone to another owner, or
/// deleted, it is refused as a stale row.
#[tokio::test]
async fn a_list_write_goes_while_the_row_is_still_the_users() {
    let db = db().await;
    let owner = staff(pk(10), "notes", OWN_UPDATE);
    let ctx = GateCtx {
        db: &db,
        user: &owner,
    };
    let proof = authorize_row::<Update, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    still_granted(proof, &db).await.unwrap();
    assert_eq!(
        owner_of(&db, 1).await,
        Some(Some(pk(10))),
        "nothing is written"
    );
}

#[tokio::test]
async fn a_list_write_is_refused_if_the_row_changed_owner_in_between() {
    let db = db().await;
    let owner = staff(pk(10), "notes", OWN_UPDATE);
    let ctx = GateCtx {
        db: &db,
        user: &owner,
    };
    let proof = authorize_row::<Update, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    reassign(&db, 1, pk(20)).await;
    let err = still_granted(proof, &db).await.unwrap_err();
    assert_eq!(*err.reason(), RefusalReason::StaleRow);
}

#[tokio::test]
async fn a_list_write_is_refused_if_the_row_vanished_in_between() {
    let db = db().await;
    let owner = staff(pk(10), "notes", OWN_UPDATE);
    let ctx = GateCtx {
        db: &db,
        user: &owner,
    };
    let proof = authorize_row::<Update, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    note::Entity::delete_by_id(1).exec(&*db).await.unwrap();
    let err = still_granted(proof, &db).await.unwrap_err();
    assert_eq!(*err.reason(), RefusalReason::StaleRow);
}

/// The same change of owner costs a full right nothing: its proof never
/// named an owner.
#[tokio::test]
async fn a_list_write_under_a_full_right_ignores_the_owner() {
    let db = db().await;
    let editor = staff(pk(10), "notes", FULL_UPDATE);
    let ctx = GateCtx {
        db: &db,
        user: &editor,
    };
    let proof = authorize_row::<Update, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    reassign(&db, 1, pk(20)).await;
    still_granted(proof, &db).await.unwrap();
}

#[tokio::test]
async fn a_delete_lands_once_and_a_vanished_row_is_refused() {
    let db = db().await;
    let editor = staff(
        pk(10),
        "notes",
        [false, false, false, false, true, false, false],
    );
    let ctx = GateCtx {
        db: &db,
        user: &editor,
    };
    let first = authorize_row::<Delete, note::Entity>(&ctx, 2)
        .await
        .unwrap();
    let second = authorize_row::<Delete, note::Entity>(&ctx, 2)
        .await
        .unwrap();
    delete(first, &db).await.unwrap();
    assert!(owner_of(&db, 2).await.is_none());
    assert!(delete(second, &db).await.is_err(), "already gone");
}

#[tokio::test]
async fn an_admin_update_is_refused_if_the_account_was_promoted_in_between() {
    let db = db().await;
    let mut manager = staff(
        pk(40),
        "users",
        [false, true, false, true, false, false, false],
    );

    manager.rang = crate::auth::permissions::rank::Rang::Admin;
    manager.droits = manager.groupes[0].permissions.clone();

    let ctx = GateCtx {
        db: &db,
        user: &manager,
    };
    let proof = authorize_row::<Update, user::Entity>(&ctx, pk(31))
        .await
        .unwrap();
    user::ActiveModel {
        id: Set(pk(31)),
        is_superuser: Set(true),
        ..Default::default()
    }
    .update(&*db)
    .await
    .unwrap();
    let changes = user::ActiveModel {
        email: Set("taken@evil.example".into()),
        ..Default::default()
    };
    assert!(update(proof, changes, &db).await.is_err());
    let account = user::Entity::find_by_id(pk(31))
        .one(&*db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(account.email, "member@example.com", "nothing written");
}

#[tokio::test]
async fn an_insert_needs_and_consumes_a_create_proof() {
    let db = db().await;
    let creator = staff(
        pk(10),
        "notes",
        [true, false, false, false, false, false, false],
    );
    let proof = authorize_create::<note::Entity>(&GateCtx {
        db: &db,
        user: &creator,
    })
    .unwrap();
    let row = insert(
        proof,
        note::ActiveModel {
            id: Set(7),
            owner_id: Set(Some(pk(10))),
        },
        &db,
    )
    .await
    .unwrap();
    assert_eq!(row.id, 7);
    assert_eq!(owner_of(&db, 7).await, Some(Some(pk(10))));
}

fn accounts_manager() -> crate::auth::user::current_user::CurrentUser {
    let mut manager = staff(
        pk(40),
        "users",
        [true, true, false, true, false, false, false],
    );
    manager.rang = crate::auth::permissions::rank::Rang::Superuser;
    manager.droits = manager.groupes[0].permissions.clone();
    manager
}

async fn account(db: &ADb, id: crate::schema::pk_type::Pk) -> user::Model {
    user::Entity::find_by_id(id).one(db).await.unwrap().unwrap()
}

/// A superuser's proof would reach this lambda. The flag still does not
/// go out with the email: both stay as they were.
#[tokio::test]
async fn an_update_that_sets_a_rank_flag_writes_nothing() {
    let db = db().await;
    let manager = accounts_manager();
    let ctx = GateCtx {
        db: &db,
        user: &manager,
    };
    let proof = authorize_row::<Update, user::Entity>(&ctx, pk(31))
        .await
        .unwrap();
    let err = update(
        proof,
        user::ActiveModel {
            email: Set("taken@evil.example".into()),
            is_dirigeant: Set(true),
            ..Default::default()
        },
        &db,
    )
    .await
    .unwrap_err();
    assert_eq!(*err.reason(), RefusalReason::RankNotWritable);
    let row = account(&db, pk(31)).await;
    assert_eq!(row.email, "member@example.com");
    assert!(!row.is_dirigeant);
    assert!(!row.is_admin);
    assert!(!row.is_superuser);
}

/// `false` on an admin is a demotion, and it does not belong here either.
#[tokio::test]
async fn an_update_that_clears_a_rank_flag_writes_nothing() {
    let db = db().await;
    let manager = accounts_manager();
    let ctx = GateCtx {
        db: &db,
        user: &manager,
    };
    let proof = authorize_row::<Update, user::Entity>(&ctx, pk(33))
        .await
        .unwrap();
    let err = update(
        proof,
        user::ActiveModel {
            is_admin: Set(false),
            ..Default::default()
        },
        &db,
    )
    .await
    .unwrap_err();
    assert_eq!(*err.reason(), RefusalReason::RankNotWritable);
    assert!(account(&db, pk(33)).await.is_admin);
}

#[tokio::test]
async fn an_insert_that_sets_a_rank_flag_creates_nothing() {
    let db = db().await;
    let manager = accounts_manager();
    let proof = authorize_create::<user::Entity>(&GateCtx {
        db: &db,
        user: &manager,
    })
    .unwrap();
    let err = insert(
        proof,
        user::ActiveModel {
            username: Set("neo".into()),
            email: Set("neo@example.com".into()),
            password: Set("x".into()),
            is_superuser: Set(true),
            ..Default::default()
        },
        &db,
    )
    .await
    .unwrap_err();
    assert_eq!(*err.reason(), RefusalReason::RankNotWritable);
    let found = user::Entity::find()
        .filter(user::Column::Username.eq("neo"))
        .one(&*db)
        .await
        .unwrap();
    assert!(found.is_none());
}

/// Explicit `false` is the table default: the new account is a lambda.
#[tokio::test]
async fn an_insert_that_only_clears_rank_flags_creates_a_lambda() {
    let db = db().await;
    let manager = accounts_manager();
    let proof = authorize_create::<user::Entity>(&GateCtx {
        db: &db,
        user: &manager,
    })
    .unwrap();
    let row = insert(
        proof,
        user::ActiveModel {
            username: Set("neo".into()),
            email: Set("neo@example.com".into()),
            password: Set("x".into()),
            is_active: Set(false),
            is_superuser: Set(false),
            is_dirigeant: Set(false),
            is_admin: Set(false),
            ..Default::default()
        },
        &db,
    )
    .await
    .unwrap();
    assert!(!row.is_superuser);
    assert!(!row.is_dirigeant);
    assert!(!row.is_admin);
}
