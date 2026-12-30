//! Who reaches which account: every rank on every rank, through every
//! operation the admin has on an account.
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, Value};

use super::{
    expected::{ALL, MASKS, has, mask},
    on_every_engine,
    subject::{
        FULL_ADMIN, Holder, NOTES, RANKS, actor, every_column, grant, put_account, put_everyone,
        put_group, sent, signed_in, stored, take_history,
    },
};
use crate::{
    aliases::ADb,
    auth::{
        constants::RANK_FLAGS,
        gate::{
            account::{membership::set_memberships, rank::set_rank, rights_grid::set_admin_rights},
            decision::{
                check::{GateCtx, authorize_list, authorize_row},
                operation::{ResetPassword, Update},
            },
            test_support::fixtures::pk,
            write::{
                bulk::{BulkChange, bulk_as},
                guarded_write,
                save::save_as,
            },
        },
        model_meta::ModelMeta,
        permissions::{
            Permission,
            rank::Rank,
            rights::{Crud, CrudAction},
            user_groups,
        },
        user::{self, current_user::CurrentUser},
    },
    forms::data::save::SaveAction,
};

/// The account every operation aims at.
const TARGET: u8 = 40;
const USERS: &str = user::Entity::KEY;

async fn target(db: &ADb) -> Option<user::Model> {
    user::Entity::find_by_id(pk(TARGET)).one(db).await.unwrap()
}

/// Edit, delete, their grouped forms and the reset, by `user` on an account
/// of rank `rank`.
async fn on_an_account(
    db: &ADb,
    user: &CurrentUser,
    rank: Rank,
    edit: bool,
    delete: bool,
    who: &str,
) {
    let key = pk(TARGET).to_string();
    put_account(db, TARGET, rank, true).await;

    let mut form = sent::<user::Entity>(user, Some(&key), &[("email", "new@example.com")]);
    let done = save_as::<user::Entity>(&mut form, SaveAction::Save, db).await;
    assert_eq!(done.is_ok(), edit, "{who}: edit");
    let changed = target(db).await.unwrap().email == "new@example.com";
    assert_eq!(changed, edit, "{who}: edit");

    let off = BulkChange::Set(user::Column::IsActive, Value::from(false));
    let done = bulk_as::<user::Entity>(user, &[pk(TARGET)], &off, db).await;
    assert_eq!(done.is_ok(), edit, "{who}: deactivate");
    assert_eq!(
        !target(db).await.unwrap().is_active,
        edit,
        "{who}: deactivate"
    );

    let reset =
        authorize_row::<ResetPassword, user::Entity>(&GateCtx { db, user }, pk(TARGET)).await;
    let reached = match reset {
        Ok(proof) => {
            use crate::auth::gate::Guarded;
            user::Entity::find_by_id(pk(TARGET))
                .filter(proof.conditions())
                .one(db)
                .await
                .unwrap()
                .is_some()
        }
        Err(_) => false,
    };
    assert_eq!(reached, edit, "{who}: reset the password");

    let mut form = sent::<user::Entity>(user, Some(&key), &[]);
    let done = save_as::<user::Entity>(&mut form, SaveAction::Delete, db).await;
    assert_eq!(done.is_ok(), delete, "{who}: delete");
    assert_eq!(target(db).await.is_none(), delete, "{who}: delete");

    put_account(db, TARGET, rank, true).await;
    let done = bulk_as::<user::Entity>(user, &[pk(TARGET)], &BulkChange::Delete, db).await;
    assert_eq!(done.is_ok(), delete, "{who}: grouped delete");
    assert_eq!(target(db).await.is_none(), delete, "{who}: grouped delete");
    take_history(db).await;
}

/// Every rank on every rank: only a strictly lower one is reached.
async fn an_account_is_reached_from_above_alone(db: ADb) {
    put_everyone(&db).await;
    let admin = actor(Rank::Admin);
    grant(
        &db,
        Holder::Account(admin),
        USERS,
        ALL,
        &every_column(USERS),
    )
    .await;
    // A member's own rows, from a former rank, open nothing.
    let member = actor(Rank::Member);
    grant(
        &db,
        Holder::Account(member),
        USERS,
        ALL,
        &every_column(USERS),
    )
    .await;
    for by in RANKS {
        let user = signed_in(&db, actor(by)).await;
        for on in RANKS {
            let reached = by > on;
            let who = format!("{by:?} on {on:?}");
            on_an_account(&db, &user, on, reached, reached, &who).await;
        }
    }
}

/// An admin's 128 masks on the accounts. They have no owner: an `_own`
/// right opens none, his own account included.
async fn an_admins_mask_on_the_accounts(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    for held in 0..MASKS {
        grant(&db, Holder::Account(n), USERS, held, &every_column(USERS)).await;
        let user = signed_in(&db, n).await;
        let gate = GateCtx {
            db: &db,
            user: &user,
        };
        assert_eq!(
            authorize_list::<user::Entity>(&gate).is_ok(),
            has(held, Crud::Read),
            "{held:07b}: list"
        );
        for on in [Rank::Member, Rank::Admin] {
            on_an_account(
                &db,
                &user,
                on,
                has(held, Crud::Update) && on == Rank::Member,
                has(held, Crud::Delete) && on == Rank::Member,
                &format!("{held:07b} on {on:?}"),
            )
            .await;
        }
    }
}

/// Nobody touches their own account through the admin.
async fn nobody_reaches_their_own_account(db: ADb) {
    put_everyone(&db).await;
    let admin = actor(Rank::Admin);
    grant(
        &db,
        Holder::Account(admin),
        USERS,
        ALL,
        &every_column(USERS),
    )
    .await;
    for rank in RANKS {
        let n = actor(rank);
        let user = signed_in(&db, n).await;
        let before = user::Entity::find_by_id(pk(n)).one(&db).await.unwrap();
        let key = pk(n).to_string();
        let mut edit = sent::<user::Entity>(&user, Some(&key), &[("email", "me@example.com")]);
        let mut delete = sent::<user::Entity>(&user, Some(&key), &[]);
        let own = [pk(n)];
        assert!(
            save_as::<user::Entity>(&mut edit, SaveAction::Save, &db)
                .await
                .is_err()
        );
        assert!(
            save_as::<user::Entity>(&mut delete, SaveAction::Delete, &db)
                .await
                .is_err()
        );
        assert!(
            bulk_as::<user::Entity>(&user, &own, &BulkChange::Delete, &db)
                .await
                .is_err()
        );
        for to in RANKS {
            assert!(
                set_rank(&user, &own, to, &db).await.is_err(),
                "{rank:?} to {to:?}"
            );
        }
        assert!(
            set_admin_rights(&user, pk(n), &[], &db).await.is_err(),
            "{rank:?}"
        );
        assert!(
            set_memberships(&user, pk(n), &[], &db).await.is_err(),
            "{rank:?}"
        );
        let after = user::Entity::find_by_id(pk(n)).one(&db).await.unwrap();
        assert_eq!(after, before, "{rank:?}");
    }
    assert!(take_history(&db).await.is_empty());
}

/// The 64 changes of rank: from a director up, on a lower account, towards
/// a rank below one's own. An account that leaves the admins loses its grid.
async fn a_rank_is_given_from_above(db: ADb) {
    put_everyone(&db).await;
    let admin = actor(Rank::Admin);
    grant(
        &db,
        Holder::Account(admin),
        USERS,
        ALL,
        &every_column(USERS),
    )
    .await;
    for by in RANKS {
        let user = signed_in(&db, actor(by)).await;
        for from in RANKS {
            for to in RANKS {
                let who = format!("{by:?}: {from:?} to {to:?}");
                put_account(&db, TARGET, from, true).await;
                grant(&db, Holder::Account(TARGET), NOTES, ALL, &[]).await;
                let allowed = by >= Rank::Director && from < by && to < by;
                let done = set_rank(&user, &[pk(TARGET)], to, &db).await;
                assert_eq!(done.is_ok(), allowed, "{who}: {done:?}");
                let now = Rank::from(&target(&db).await.unwrap());
                assert_eq!(now, if allowed { to } else { from }, "{who}");
                let left = allowed && from == Rank::Admin && to != Rank::Admin;
                let grid = stored(&db, Holder::Account(TARGET), NOTES).await;
                assert_eq!(grid == 0, left, "{who}: grid");
                assert_eq!(take_history(&db).await.len(), usize::from(allowed), "{who}");
            }
        }
    }
}

/// A rank sent with an account's form, on an edit or on a create, refuses
/// the whole write.
async fn a_rank_is_never_a_form_field(db: ADb) {
    put_everyone(&db).await;
    let admin = actor(Rank::Admin);
    grant(
        &db,
        Holder::Account(admin),
        USERS,
        ALL,
        &every_column(USERS),
    )
    .await;
    let key = pk(TARGET).to_string();
    for by in [Rank::Admin, Rank::Director, Rank::Superuser] {
        let user = signed_in(&db, actor(by)).await;
        for flag in RANK_FLAGS {
            put_account(&db, TARGET, Rank::Member, true).await;
            let values = [("email", "new@example.com"), (flag, "true")];
            let mut form = sent::<user::Entity>(&user, Some(&key), &values);
            let done = save_as::<user::Entity>(&mut form, SaveAction::Save, &db).await;
            assert!(done.is_err(), "{by:?} edits with {flag}");
            let row = target(&db).await.unwrap();
            assert_eq!(Rank::from(&row), Rank::Member, "{by:?} edits with {flag}");
            assert_ne!(row.email, "new@example.com", "{by:?}: nothing written");

            let values = [
                ("username", "new"),
                ("email", "n@example.com"),
                (flag, "true"),
            ];
            let mut form = sent::<user::Entity>(&user, None, &values);
            let done = save_as::<user::Entity>(&mut form, SaveAction::Save, &db).await;
            assert!(done.is_err(), "{by:?} creates with {flag}");
            let created = user::Entity::find()
                .filter(user::Column::Username.eq("new"))
                .one(&db)
                .await
                .unwrap();
            assert!(created.is_none(), "{by:?} creates with {flag}");
        }
    }
    assert!(take_history(&db).await.is_empty());
}

/// An account promoted between the gate and the write is out of reach: the
/// proof is checked again by the write.
async fn a_promotion_stops_a_write_already_allowed(db: ADb) {
    put_everyone(&db).await;
    let admin = actor(Rank::Admin);
    grant(
        &db,
        Holder::Account(admin),
        USERS,
        ALL,
        &every_column(USERS),
    )
    .await;
    let user = signed_in(&db, admin).await;
    let gate = GateCtx {
        db: &db,
        user: &user,
    };
    for promoted in [Rank::Admin, Rank::Director, Rank::Superuser] {
        put_account(&db, TARGET, Rank::Member, true).await;
        let update = authorize_row::<Update, user::Entity>(&gate, pk(TARGET))
            .await
            .unwrap();
        let delete = authorize_row::<crate::auth::gate::Delete, user::Entity>(&gate, pk(TARGET))
            .await
            .unwrap();
        put_account(&db, TARGET, promoted, true).await;
        let change = user::ActiveModel {
            email: sea_orm::Set("new@example.com".into()),
            ..Default::default()
        };
        assert!(guarded_write::update(update, change, &*db).await.is_err());
        assert!(guarded_write::delete(delete, &*db).await.is_err());
        assert_ne!(target(&db).await.unwrap().email, "new@example.com");
    }
}

/// Setting an admin's grid and an account's groups, every rank on every
/// rank. Group 1 is a director's, group 2 an admin's: the latter takes site
/// accounts only, and an admin fills his own groups alone.
async fn grids_and_groups_are_set_from_above(db: ADb) {
    put_everyone(&db).await;
    let admin = actor(Rank::Admin);
    let groups = crate::auth::permissions::group::Entity::KEY;
    let floor = mask(&[
        Crud::Create,
        Crud::ReadOwn,
        Crud::UpdateOwn,
        Crud::DeleteOwn,
    ]);
    grant(
        &db,
        Holder::Account(admin),
        groups,
        floor,
        &every_column(groups),
    )
    .await;
    grant(
        &db,
        Holder::Account(admin),
        USERS,
        ALL,
        &every_column(USERS),
    )
    .await;
    put_group(&db, 1, actor(Rank::Director)).await;
    put_group(&db, 2, admin).await;
    put_group(&db, 3, FULL_ADMIN).await;
    let grid = [Permission {
        resource_key: NOTES.into(),
        crud: CrudAction::from_fn(|_| true),
        columns: Vec::new(),
    }];
    for by in RANKS {
        let user = signed_in(&db, actor(by)).await;
        for on in RANKS {
            let who = format!("{by:?} on {on:?}");
            put_account(&db, TARGET, on, true).await;
            let done = set_admin_rights(&user, pk(TARGET), &grid, &db).await;
            let allowed = by >= Rank::Director && on == Rank::Admin;
            assert_eq!(done.is_ok(), allowed, "{who}: grid");
            let now = stored(&db, Holder::Account(TARGET), NOTES).await;
            assert_eq!(now, if allowed { ALL } else { 0 }, "{who}: grid");

            for (wanted, allowed) in [
                (vec![], by > on),
                (vec![1], by > on && by >= Rank::Director),
                (vec![2], by > on && on == Rank::Member),
                (
                    vec![3],
                    by > on && by >= Rank::Director && on == Rank::Member,
                ),
                (
                    vec![1, 2],
                    by > on && by >= Rank::Director && on == Rank::Member,
                ),
                (vec![99], false),
            ] {
                user_groups::Entity::delete_many().exec(&db).await.unwrap();
                let done = set_memberships(&user, pk(TARGET), &wanted, &db).await;
                assert_eq!(done.is_ok(), allowed, "{who}: groups {wanted:?}");
                let mut now: Vec<i32> = user_groups::Entity::find()
                    .all(&db)
                    .await
                    .unwrap()
                    .into_iter()
                    .map(|row| row.group_id)
                    .collect();
                now.sort_unstable();
                assert_eq!(
                    now,
                    if allowed { wanted.clone() } else { vec![] },
                    "{who}: {wanted:?}"
                );
            }
        }
    }
}

on_every_engine!(
    an_account_is_reached_from_above_alone,
    an_admins_mask_on_the_accounts,
    nobody_reaches_their_own_account,
    a_rank_is_given_from_above,
    a_rank_is_never_a_form_field,
    a_promotion_stops_a_write_already_allowed,
    grids_and_groups_are_set_from_above,
);
