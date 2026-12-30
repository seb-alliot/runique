//! The framework's own tables: never through a group, and the groups of an
//! admin are his alone.
use sea_orm::{EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set};

use super::{
    expected::{MASKS, Row, has, mask, opens},
    on_every_engine,
    subject::{
        FIRST, Holder, actor, every_column, grant, put_everyone, put_group, sent, signed_in, stored,
    },
};
use crate::{
    aliases::ADb,
    auth::{
        constants::resource_key::FRAMEWORK_KEYS,
        gate::{
            Guarded,
            account::rights_grid::{set_admin_rights, set_group_rights},
            decision::check::{GateCtx, authorize_list},
            test_support::fixtures::{pk, staff},
            write::save::save_as,
        },
        model_meta::ModelMeta,
        permissions::{
            Permission, group, group_rights,
            rank::Rank,
            rights::{Crud, CrudAction},
        },
    },
    forms::data::save::SaveAction,
};

const GROUPS: &str = group::Entity::KEY;

/// No group holds a right on them: the operation refuses it to everyone,
/// the database refuses the row, and a member's rights ignore it.
async fn a_group_never_opens_a_framework_table(db: ADb) {
    put_everyone(&db).await;
    put_group(&db, 1, actor(Rank::Director)).await;
    for key in FRAMEWORK_KEYS {
        for right in Crud::ALL {
            let ask = Permission {
                resource_key: (*key).into(),
                crud: CrudAction::from_fn(|r| r == right),
                columns: Vec::new(),
            };
            for rank in [Rank::Director, Rank::Superuser] {
                let user = signed_in(&db, actor(rank)).await;
                let done = set_group_rights(&user, 1, std::slice::from_ref(&ask), &db).await;
                assert!(done.is_err(), "{rank:?} gives {right:?} on {key}");
            }
        }
        let row = group_rights::ActiveModel {
            group_id: Set(Some(1)),
            user_id: Set(None),
            resource_key: Set((*key).into()),
            column_name: Set(String::new()),
            can_read: Set(true),
            ..Default::default()
        };
        let done = group_rights::Entity::insert(row).exec(&db).await;
        assert!(done.is_err(), "the database refuses {key}");
        assert_eq!(stored(&db, Holder::Group(1), key).await, 0);

        let member = staff(pk(actor(Rank::Member)), key, [true; 7]);
        let rights = member.rights_on(key).crud;
        assert!(Crud::ALL.into_iter().all(|r| !rights.has(r)), "{key}");
    }
}

async fn group_ids(db: &ADb) -> Vec<i32> {
    group::Entity::find()
        .select_only()
        .column(group::Column::Id)
        .order_by_asc(group::Column::Id)
        .into_tuple()
        .all(db)
        .await
        .unwrap()
}

/// The 128 masks a director may try on an admin's groups: refused with a
/// full right, whoever ticks it; the others open his own groups alone.
async fn an_admin_only_ever_reaches_his_own_groups(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    let full = mask(&[Crud::Read, Crud::Update, Crud::Delete]);
    let rows = [(FIRST, Row::Own), (FIRST + 1, Row::Another)];
    for held in 0..MASKS {
        let ask = Permission {
            resource_key: GROUPS.into(),
            crud: CrudAction::from_fn(|right| has(held, right)),
            columns: Vec::new(),
        };
        grant(&db, Holder::Account(n), GROUPS, 0, &[]).await;
        for rank in [Rank::Director, Rank::Superuser] {
            let by = signed_in(&db, actor(rank)).await;
            let done = set_admin_rights(&by, pk(n), std::slice::from_ref(&ask), &db).await;
            assert_eq!(done.is_ok(), held & full == 0, "{rank:?} gives {held:07b}");
        }
        if held & full != 0 {
            assert_eq!(stored(&db, Holder::Account(n), GROUPS).await, 0);
            continue;
        }

        grant(&db, Holder::Account(n), GROUPS, held, &every_column(GROUPS)).await;
        let user = signed_in(&db, n).await;
        group::Entity::delete_many().exec(&db).await.unwrap();
        put_group(&db, FIRST, n).await;
        put_group(&db, FIRST + 1, actor(Rank::Director)).await;
        let gate = GateCtx {
            db: &db,
            user: &user,
        };
        let listed: Vec<i32> = match authorize_list::<group::Entity>(&gate) {
            Ok(proof) => group::Entity::find()
                .select_only()
                .column(group::Column::Id)
                .filter(proof.conditions())
                .into_tuple()
                .all(&db)
                .await
                .unwrap(),
            Err(_) => Vec::new(),
        };
        let readable = if has(held, Crud::ReadOwn) {
            vec![FIRST]
        } else {
            vec![]
        };
        assert_eq!(listed, readable, "{held:07b}: list");

        for (id, row) in rows {
            let key = id.to_string();
            let who = format!("{held:07b} on {row:?}");
            let mut form = sent::<group::Entity>(&user, Some(&key), &[("name", "renamed")]);
            let done = save_as::<group::Entity>(&mut form, SaveAction::Save, &db).await;
            let allowed = opens(held, Crud::Update, Crud::UpdateOwn, row);
            assert_eq!(done.is_ok(), allowed, "{who}: update");

            // Handing it over is not an edit: the manager stays.
            let to = pk(super::subject::FULL_ADMIN).to_string();
            let mut form = sent::<group::Entity>(&user, Some(&key), &[("manager_id", &to)]);
            let _ = save_as::<group::Entity>(&mut form, SaveAction::Save, &db).await;
            let stays = group::Entity::find_by_id(id)
                .one(&db)
                .await
                .unwrap()
                .unwrap();
            assert_ne!(stays.manager_id, pk(super::subject::FULL_ADMIN), "{who}");
        }

        let mut form = sent::<group::Entity>(&user, None, &[("name", "new")]);
        let done = save_as::<group::Entity>(&mut form, SaveAction::Save, &db).await;
        assert_eq!(
            done.is_ok(),
            has(held, Crud::Create),
            "{held:07b}: create {done:?}"
        );
        let new = group::Entity::find()
            .order_by_asc(group::Column::Id)
            .all(&db)
            .await
            .unwrap()
            .into_iter()
            .find(|g| g.name == "new");
        assert_eq!(new.is_some(), has(held, Crud::Create), "{held:07b}: create");
        if let Some(new) = new {
            assert_eq!(new.manager_id, pk(n), "he answers for what he creates");
            group::Entity::delete_by_id(new.id).exec(&db).await.unwrap();
        }

        for (id, row) in rows {
            let key = id.to_string();
            let mut form = sent::<group::Entity>(&user, Some(&key), &[]);
            let done = save_as::<group::Entity>(&mut form, SaveAction::Delete, &db).await;
            let allowed = opens(held, Crud::Delete, Crud::DeleteOwn, row);
            assert_eq!(done.is_ok(), allowed, "{held:07b} on {row:?}: delete");
            assert_eq!(
                !group_ids(&db).await.contains(&id),
                allowed,
                "{held:07b}: delete"
            );
        }
    }
}

on_every_engine!(
    a_group_never_opens_a_framework_table,
    an_admin_only_ever_reaches_his_own_groups,
);
