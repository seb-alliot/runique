use sea_orm::{EntityTrait, PaginatorTrait};

use super::*;
use crate::{
    aliases::ADb,
    auth::gate::{
        decision::{
            operation::{Delete, ResetPassword, Update},
            proof::Guarded,
        },
        test_support::fixtures::{db, note, pk, staff},
    },
};

async fn visible_notes(ctx: &GateCtx<'_>) -> u64 {
    let proof = authorize_list::<note::Entity>(ctx).unwrap();
    note::Entity::find()
        .filter(proof.conditions())
        .count(&**ctx.db)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_read_right_lists_every_row() {
    let db = db().await;
    let reader = staff(
        pk(10),
        "notes",
        [false, true, false, false, false, false, false],
    );
    let ctx = GateCtx {
        db: &db,
        user: &reader,
    };
    assert_eq!(visible_notes(&ctx).await, 3);
}

#[tokio::test]
async fn without_the_read_right_the_list_is_refused() {
    let db = db().await;
    let writer = staff(
        pk(10),
        "notes",
        [true, false, false, true, true, true, true],
    );
    let ctx = GateCtx {
        db: &db,
        user: &writer,
    };
    assert!(authorize_list::<note::Entity>(&ctx).is_err());
}

/// The full right opens the row as is: holding the `_own` right too must
/// not narrow the write to the user's rows.
#[tokio::test]
async fn the_full_right_adds_no_owner_condition_even_with_the_own_right() {
    use sea_orm::{DbBackend, QueryTrait};
    let db = db().await;
    let both = staff(
        pk(10),
        "notes",
        [false, false, false, true, false, true, false],
    );
    let ctx = GateCtx {
        db: &db,
        user: &both,
    };
    let proof = authorize_row::<Update, note::Entity>(&ctx, 1)
        .await
        .unwrap();
    let sql = note::Entity::find()
        .filter(proof.conditions())
        .build(DbBackend::Sqlite)
        .to_string();
    let condition = sql.split_once("WHERE").map_or("", |(_, w)| w);
    assert!(!condition.contains("owner_id"), "{sql}");
}

#[tokio::test]
async fn viewing_asks_the_read_right_and_looks_nothing_up() {
    let db = db().await;
    let reader = staff(
        pk(10),
        "notes",
        [false, true, false, false, false, false, false],
    );
    let writer = staff(
        pk(10),
        "notes",
        [true, false, false, true, true, true, true],
    );
    let proof = authorize_view::<note::Entity>(
        &GateCtx {
            db: &db,
            user: &reader,
        },
        99,
    )
    .await
    .unwrap();
    assert_eq!(
        proof.id(),
        Some(&99),
        "no lookup: a missing row still gets a proof"
    );
    assert!(
        authorize_view::<note::Entity>(
            &GateCtx {
                db: &db,
                user: &writer,
            },
            1,
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn a_right_on_another_resource_opens_nothing() {
    let db = db().await;
    let other = staff(pk(10), "users", [true, true, false, true, true, true, true]);
    let ctx = GateCtx {
        db: &db,
        user: &other,
    };
    assert!(authorize_list::<note::Entity>(&ctx).is_err());
}

#[tokio::test]
async fn an_own_right_opens_the_users_row_and_no_other() {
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
    assert!(authorize_row::<Update, note::Entity>(&ctx, 1).await.is_ok());
    assert!(
        authorize_row::<Update, note::Entity>(&ctx, 2)
            .await
            .is_err(),
        "another's row"
    );
    assert!(
        authorize_row::<Update, note::Entity>(&ctx, 3)
            .await
            .is_err(),
        "no owner"
    );
    assert!(
        authorize_row::<Update, note::Entity>(&ctx, 99)
            .await
            .is_err(),
        "no row"
    );
    assert!(
        authorize_row::<Delete, note::Entity>(&ctx, 1)
            .await
            .is_err(),
        "update_own only"
    );
}

#[tokio::test]
async fn the_full_right_opens_any_row_without_an_owner_condition() {
    let db = db().await;
    let editor = staff(
        pk(10),
        "notes",
        [false, false, false, true, false, false, false],
    );
    let ctx = GateCtx {
        db: &db,
        user: &editor,
    };
    for id in [1, 2, 3] {
        let proof = authorize_row::<Update, note::Entity>(&ctx, id)
            .await
            .unwrap();
        assert_eq!(proof.id(), Some(&id));
    }
}

/// The account in `rank` with every right on `users`: from its group and
/// on its account, so each rank finds it where it reads it.
fn manager(rank: crate::auth::permissions::rank::Rank) -> CurrentUser {
    let mut user = staff(
        pk(40),
        "users",
        [true, true, false, true, true, false, false],
    );
    user.rights = user.groups[0].permissions.clone();
    user.rank = rank;
    user
}

async fn writes_email(
    db: &ADb,
    user: &CurrentUser,
    id: Pk,
) -> Result<(), crate::auth::gate::decision::refusal::Refusal> {
    use sea_orm::Set;

    use crate::auth::gate::write::guarded_write::update;
    let ctx = GateCtx { db, user };
    let proof = authorize_row::<Update, crate::auth::user::Entity>(&ctx, id).await?;
    let changes = crate::auth::user::ActiveModel {
        email: Set("changed@example.com".into()),
        ..Default::default()
    };
    update(proof, changes, db).await
}

#[tokio::test]
async fn an_account_without_rank_writes_no_account_but_reads_them() {
    use crate::auth::permissions::rank::Rank;
    let db = db().await;
    let staff = manager(Rank::Member);
    let ctx = GateCtx {
        db: &db,
        user: &staff,
    };
    let member = pk(31);
    assert!(
        authorize_row::<Update, crate::auth::user::Entity>(&ctx, member)
            .await
            .is_err()
    );
    assert!(
        authorize_row::<Delete, crate::auth::user::Entity>(&ctx, member)
            .await
            .is_err()
    );
    assert!(
        authorize_row::<ResetPassword, crate::auth::user::Entity>(&ctx, member)
            .await
            .is_err()
    );
    assert!(
        authorize_view::<crate::auth::user::Entity>(&ctx, pk(30))
            .await
            .is_err(),
        "a group never opens a framework table, reading included"
    );
}

/// Accounts: the superuser `pk(30)`, the member `pk(31)`, the director
/// `pk(32)`, the admin `pk(33)`.
#[tokio::test]
async fn each_rank_writes_only_strictly_lower_accounts() {
    use crate::auth::permissions::rank::Rank;
    let cases = [
        (Rank::Admin, [false, true, false, false]),
        (Rank::Director, [false, true, false, true]),
        (Rank::Superuser, [false, true, true, true]),
    ];
    for (rank, expected) in cases {
        let user = manager(rank);
        for (target, allowed) in [pk(30), pk(31), pk(32), pk(33)].into_iter().zip(expected) {
            let db = db().await;
            assert_eq!(
                writes_email(&db, &user, target).await.is_ok(),
                allowed,
                "{rank:?} on {target}"
            );
        }
    }
}

/// Never oneself: the account's own row is of its own rank.
#[tokio::test]
async fn a_rank_never_writes_its_own_account() {
    use crate::auth::permissions::rank::Rank;
    let db = db().await;
    let mut admin = manager(Rank::Admin);
    admin.id = pk(33);
    assert!(writes_email(&db, &admin, pk(33)).await.is_err());
}

#[tokio::test]
async fn create_asks_the_create_right_only() {
    let db = db().await;
    let creator = staff(
        pk(10),
        "notes",
        [true, false, false, false, false, false, false],
    );
    let reader = staff(
        pk(10),
        "notes",
        [false, true, false, true, true, true, true],
    );
    assert!(
        authorize_create::<note::Entity>(&GateCtx {
            db: &db,
            user: &creator
        })
        .is_ok()
    );
    assert!(
        authorize_create::<note::Entity>(&GateCtx {
            db: &db,
            user: &reader
        })
        .is_err()
    );
}

#[tokio::test]
async fn readable_ids_keeps_a_field_only_if_every_target_is_readable() {
    let db = db().await;
    let reader = staff(
        pk(10),
        "notes",
        [false, true, false, false, false, false, false],
    );
    let ctx = GateCtx {
        db: &db,
        user: &reader,
    };
    let kept = readable_ids::<note::Entity>(&ctx, vec![1, 2, 2])
        .await
        .unwrap();
    assert_eq!(kept.ids(), &[1, 2], "deduplicated");
    assert!(
        readable_ids::<note::Entity>(&ctx, vec![1, 99])
            .await
            .is_err(),
        "one missing target refuses the field"
    );

    let blind = staff(
        pk(10),
        "notes",
        [false, false, false, true, true, true, true],
    );
    let ctx = GateCtx {
        db: &db,
        user: &blind,
    };
    assert!(
        readable_ids::<note::Entity>(&ctx, vec![1]).await.is_err(),
        "no read right"
    );
    assert!(
        readable_ids::<note::Entity>(&ctx, vec![]).await.is_ok(),
        "an empty field reads nothing"
    );
}
/// Replaces the columns of the user's only group right.
fn columns(user: &mut CurrentUser, cols: &[(&str, bool)]) {
    use crate::auth::permissions::ColumnRight;
    user.groups[0].permissions[0].columns = cols
        .iter()
        .map(|&(name, read)| ColumnRight {
            column_name: name.into(),
            can_read: read,
            can_create: false,
            can_update: true,
        })
        .collect();
}

#[tokio::test]
async fn a_read_needs_one_readable_column_beyond_the_key() {
    let db = db().await;
    let mut reader = staff(
        pk(10),
        "notes",
        [false, true, false, false, false, false, false],
    );
    let cases: [(&[(&str, bool)], bool); 4] = [
        (&[], false),
        (&[("owner_id", false)], false),
        (&[("id", true)], false),
        (&[("owner_id", true)], true),
    ];
    for (cols, readable) in cases {
        columns(&mut reader, cols);
        let ctx = GateCtx {
            db: &db,
            user: &reader,
        };
        match authorize_list::<note::Entity>(&ctx) {
            Ok(proof) => {
                assert!(readable, "{cols:?}");
                assert!(proof.readable().allows("owner_id"));
            }
            Err(refusal) => {
                assert!(!readable, "{cols:?}");
                assert_eq!(*refusal.reason(), RefusalReason::NoReadableColumn);
            }
        }
        assert_eq!(
            authorize_view::<note::Entity>(&ctx, 1).await.is_ok(),
            readable,
            "{cols:?}"
        );
    }
}

#[tokio::test]
async fn the_superuser_and_the_director_read_every_column() {
    use crate::auth::permissions::rank::Rank;
    let db = db().await;
    for rank in [Rank::Superuser, Rank::Director] {
        let mut user = staff(pk(10), "nothing", [false; 7]);
        user.rank = rank;
        let ctx = GateCtx {
            db: &db,
            user: &user,
        };
        let proof = authorize_list::<note::Entity>(&ctx).unwrap();
        assert_eq!(proof.readable(), &ReadableColumns::All, "{rank:?}");
    }
}

#[tokio::test]
async fn a_secret_column_never_counts_as_readable() {
    use crate::auth::permissions::rank::Rank;
    let db = db().await;
    let mut admin = staff(
        pk(40),
        "users",
        [false, true, false, false, false, false, false],
    );
    admin.rank = Rank::Admin;
    columns(&mut admin, &[("password", true)]);
    admin.rights = admin.groups[0].permissions.clone();
    let ctx = GateCtx {
        db: &db,
        user: &admin,
    };
    assert!(authorize_list::<crate::auth::user::Entity>(&ctx).is_err());

    columns(&mut admin, &[("password", true), ("username", true)]);
    admin.rights = admin.groups[0].permissions.clone();
    let ctx = GateCtx {
        db: &db,
        user: &admin,
    };
    assert!(authorize_list::<crate::auth::user::Entity>(&ctx).is_ok());
}
