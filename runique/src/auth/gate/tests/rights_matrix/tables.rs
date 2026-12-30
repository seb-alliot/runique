//! The 128 masks of table rights, for every kind of holder, on every
//! operation and every row.
use sea_orm::{EntityTrait, QueryFilter, QueryOrder, QuerySelect, Value};

use super::{
    expected::{ALL, MASKS, has, opens},
    on_every_engine,
    subject::{
        FIRST, FULL_ADMIN, Holder, NOTES, ROWS, actor, every_column, grant, join, note, notes,
        put_everyone, put_group, put_notes, sent, signed_in, take_history,
    },
};
use crate::{
    aliases::ADb,
    auth::{
        gate::{
            decision::{
                check::{GateCtx, authorize_list, authorize_view},
                proof::Guarded,
            },
            test_support::fixtures::pk,
            write::{
                bulk::{BulkChange, bulk_as},
                save::save_as,
            },
        },
        permissions::{rank::Rank, rights::Crud},
        user::current_user::CurrentUser,
    },
    forms::data::save::SaveAction,
};

/// Plays every operation on every row as `user`, whose table rights are
/// `held`, and compares what the database holds afterwards.
async fn every_operation(db: &ADb, n: u8, user: &CurrentUser, held: u8, who: &str) {
    let gate = GateCtx { db, user };
    let mut before = put_notes(db, n).await;
    let restore = async |changed: bool| {
        if changed {
            put_notes(db, n).await;
        }
    };

    // List: the rows in the read scope.
    let listed: Option<Vec<i32>> = match authorize_list::<note::Entity>(&gate) {
        Ok(proof) => Some(
            note::Entity::find()
                .select_only()
                .column(note::Column::Id)
                .filter(proof.conditions())
                .order_by_asc(note::Column::Id)
                .into_tuple()
                .all(db)
                .await
                .unwrap(),
        ),
        Err(_) => None,
    };
    let readable: Vec<i32> = ROWS
        .iter()
        .filter(|(_, row)| opens(held, Crud::Read, Crud::ReadOwn, *row))
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(
        listed,
        (has(held, Crud::Read) || has(held, Crud::ReadOwn)).then(|| readable.clone()),
        "{who}: list"
    );

    // Create: the row belongs to whoever creates it, whatever is sent.
    let forged = pk(super::subject::STRANGER).to_string();
    let mut form = sent::<note::Entity>(user, None, &[("title", "new"), ("owner_id", &forged)]);
    let created = save_as::<note::Entity>(&mut form, SaveAction::Save, db).await;
    let may_create = has(held, Crud::Create);
    assert_eq!(created.is_ok(), may_create, "{who}: create {created:?}");
    let new: Vec<note::Model> = notes(db)
        .await
        .into_iter()
        .filter(|row| !before.contains(row))
        .collect();
    assert_eq!(new.len(), usize::from(may_create), "{who}: create");
    if let [row] = new.as_slice() {
        assert_eq!(row.owner_id, Some(pk(n)), "{who}: the creator owns the row");
    }
    let trace: &[&str] = if may_create { &["create"] } else { &[] };
    assert_eq!(take_history(db).await, trace, "{who}: create");
    restore(may_create).await;

    for (id, row) in ROWS {
        let who = format!("{who}, row {row:?}");
        let key = id.to_string();

        let shown = match authorize_view::<note::Entity>(&gate, id).await {
            Ok(proof) => note::Entity::find_by_id(id)
                .filter(proof.conditions())
                .one(db)
                .await
                .unwrap()
                .is_some(),
            Err(_) => false,
        };
        assert_eq!(shown, readable.contains(&id), "{who}: view");

        let may_update = opens(held, Crud::Update, Crud::UpdateOwn, row);
        let may_delete = opens(held, Crud::Delete, Crud::DeleteOwn, row);
        let edited = |rows: &mut Vec<note::Model>| {
            for row in rows.iter_mut().filter(|row| row.id == id) {
                row.title = Some("changed".into());
            }
        };

        let mut form = sent::<note::Entity>(user, Some(&key), &[("title", "changed")]);
        let done = save_as::<note::Entity>(&mut form, SaveAction::Save, db).await;
        check(
            db,
            &before,
            done.is_ok(),
            may_update,
            "update",
            edited,
            &who,
        )
        .await;
        restore(may_update).await;

        let change = BulkChange::Set(note::Column::Title, Value::from("changed"));
        let done = bulk_as::<note::Entity>(user, &[id], &change, db).await;
        check(
            db,
            &before,
            done.is_ok(),
            may_update,
            "update",
            edited,
            &who,
        )
        .await;
        restore(may_update).await;

        let gone = |rows: &mut Vec<note::Model>| rows.retain(|row| row.id != id);
        let mut form = sent::<note::Entity>(user, Some(&key), &[]);
        let done = save_as::<note::Entity>(&mut form, SaveAction::Delete, db).await;
        check(db, &before, done.is_ok(), may_delete, "delete", gone, &who).await;
        restore(may_delete).await;

        let done = bulk_as::<note::Entity>(user, &[id], &BulkChange::Delete, db).await;
        check(db, &before, done.is_ok(), may_delete, "delete", gone, &who).await;
        restore(may_delete).await;
    }

    // Grouped on the account's row and a stranger's: one refusal, nothing written.
    let both = [FIRST, FIRST + 1];
    let who = format!("{who}, two rows");
    let change = BulkChange::Set(note::Column::Title, Value::from("changed"));
    let done = bulk_as::<note::Entity>(user, &both, &change, db).await;
    assert_eq!(done.is_ok(), has(held, Crud::Update), "{who}: update");
    if done.is_err() {
        assert_eq!(notes(db).await, before, "{who}: update");
    }
    restore(done.is_ok()).await;
    let done = bulk_as::<note::Entity>(user, &both, &BulkChange::Delete, db).await;
    assert_eq!(done.is_ok(), has(held, Crud::Delete), "{who}: delete");
    if done.is_ok() {
        before.retain(|row| !both.contains(&row.id));
    }
    assert_eq!(notes(db).await, before, "{who}: delete");
    take_history(db).await;
}

/// A write that goes through changes its row alone and leaves one history
/// row; one that is refused leaves neither.
async fn check(
    db: &ADb,
    before: &[note::Model],
    done: bool,
    allowed: bool,
    action: &str,
    change: impl Fn(&mut Vec<note::Model>),
    who: &str,
) {
    assert_eq!(done, allowed, "{who}: {action}");
    let mut rows = before.to_vec();
    if allowed {
        change(&mut rows);
    }
    assert_eq!(notes(db).await, rows, "{who}: {action}");
    let trace: &[&str] = if allowed { &[action] } else { &[] };
    assert_eq!(take_history(db).await, trace, "{who}: {action}");
}

/// A member's rights are his group's: rows on his own account, left from a
/// former rank, open nothing.
async fn a_member_has_the_rights_of_his_group(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Member);
    put_group(&db, 1, actor(Rank::Director)).await;
    join(&db, n, 1).await;
    grant(&db, Holder::Account(n), NOTES, ALL, &every_column(NOTES)).await;
    for held in 0..MASKS {
        grant(&db, Holder::Group(1), NOTES, held, &every_column(NOTES)).await;
        let user = signed_in(&db, n).await;
        every_operation(&db, n, &user, held, &format!("group {held:07b}")).await;
    }
}

/// The same behind an admin manager who holds everything himself.
async fn a_group_under_an_admin_gives_its_rights(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Member);
    put_group(&db, 1, FULL_ADMIN).await;
    join(&db, n, 1).await;
    for held in 0..MASKS {
        grant(&db, Holder::Group(1), NOTES, held, &every_column(NOTES)).await;
        let user = signed_in(&db, n).await;
        every_operation(&db, n, &user, held, &format!("group {held:07b}")).await;
    }
}

/// An admin's rights are his grid's: a group that opens everything adds
/// nothing to it.
async fn an_admin_has_the_rights_of_his_grid(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    put_group(&db, 1, actor(Rank::Director)).await;
    join(&db, n, 1).await;
    grant(&db, Holder::Group(1), NOTES, ALL, &every_column(NOTES)).await;
    for held in 0..MASKS {
        grant(&db, Holder::Account(n), NOTES, held, &every_column(NOTES)).await;
        let user = signed_in(&db, n).await;
        every_operation(&db, n, &user, held, &format!("grid {held:07b}")).await;
    }
}

/// A director and the superuser do everything, with no row at all or with
/// rows that tick nothing.
async fn the_ranks_above_need_no_grid(db: ADb) {
    put_everyone(&db).await;
    for rank in [Rank::Director, Rank::Superuser] {
        let n = actor(rank);
        for refused_by_a_row in [false, true] {
            if refused_by_a_row {
                grant(&db, Holder::Account(n), NOTES, 0, &[]).await;
            }
            let user = signed_in(&db, n).await;
            every_operation(&db, n, &user, ALL, &format!("{rank:?}")).await;
        }
    }
}

on_every_engine!(
    a_member_has_the_rights_of_his_group,
    a_group_under_an_admin_gives_its_rights,
    an_admin_has_the_rights_of_his_grid,
    the_ranks_above_need_no_grid,
);
