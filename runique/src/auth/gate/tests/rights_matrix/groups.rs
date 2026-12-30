//! What a member receives from groups: which ones count, how they add up,
//! and the ceiling an admin manager puts on them.
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, sea_query::Expr};

use super::{
    expected::{ALL, MASKS, capped, has, mask},
    on_every_engine,
    subject::{
        Holder, NOTES, RANKS, actor, column, every_column, grant, join, loaded, put_account,
        put_everyone, put_group, signed_in,
    },
};
use crate::{
    aliases::ADb,
    auth::{
        gate::test_support::fixtures::pk,
        permissions::{group, rank::Rank, rights::Crud, user_groups},
        user::{self, current_user::CurrentUser},
    },
};

/// The table rights the account has on the notes, whatever gives them.
fn held(user: &CurrentUser) -> u8 {
    let rights = user.rights_on(NOTES).crud;
    let ticked: Vec<Crud> = Crud::ALL.into_iter().filter(|r| rights.has(*r)).collect();
    mask(&ticked)
}

/// A group counts when it is active, its manager is active and an admin at
/// least, and the account belongs to it. It opens the admin when it is a
/// staff group on top.
async fn a_group_counts_only_with_a_working_manager(db: ADb) {
    put_everyone(&db).await;
    let member = actor(Rank::Member);
    let manager = 40;
    for rank in RANKS {
        for case in 0..16u8 {
            let [works, active, staff, belongs] = [1, 2, 4, 8].map(|bit| case & bit != 0);
            let who = format!(
                "manager {rank:?} active {works}, group active {active} staff {staff}, member {belongs}"
            );
            group::Entity::delete_many().exec(&db).await.unwrap();
            put_account(&db, manager, rank, works).await;
            grant(
                &db,
                Holder::Account(manager),
                NOTES,
                ALL,
                &every_column(NOTES),
            )
            .await;
            put_group(&db, 1, manager).await;
            grant(&db, Holder::Group(1), NOTES, ALL, &every_column(NOTES)).await;
            group::Entity::update_many()
                .col_expr(group::Column::IsActive, Expr::value(active))
                .col_expr(group::Column::IsStaff, Expr::value(staff))
                .exec(&db)
                .await
                .unwrap();
            if belongs {
                join(&db, member, 1).await;
            }
            let user = signed_in(&db, member).await;
            let counts = works && active && belongs && rank > Rank::Member;
            assert_eq!(held(&user), if counts { ALL } else { 0 }, "{who}");
            assert_eq!(user.can_access_admin(), counts && staff, "{who}");
        }
    }
}

/// 128 groups, one per mask, under an admin whose grid goes through the 128
/// masks: the 16 384 pairs. Each group gives what the grid covers, and the
/// account the union of them all.
async fn an_admin_manager_caps_every_group(db: ADb) {
    put_everyone(&db).await;
    let member = actor(Rank::Member);
    let manager = actor(Rank::Admin);
    for asked in 0..MASKS {
        let id = i32::from(asked) + 1;
        put_group(&db, id, manager).await;
        grant(&db, Holder::Group(id), NOTES, asked, &[]).await;
        join(&db, member, id).await;
    }
    for grid in 0..MASKS {
        grant(&db, Holder::Account(manager), NOTES, grid, &[]).await;
        let user = signed_in(&db, member).await;
        assert_eq!(user.groups.len(), usize::from(MASKS));
        for group in &user.groups {
            let asked = u8::try_from(group.id - 1).unwrap();
            assert_eq!(
                loaded(group.permissions.iter().find(|p| p.resource_key == NOTES)),
                capped(asked, grid),
                "group {asked:07b} under grid {grid:07b}"
            );
        }
        assert_eq!(held(&user), capped(ALL, grid), "union under {grid:07b}");
    }
    // Without any row, the manager covers nothing.
    crate::auth::permissions::group_rights::Entity::delete_many()
        .filter(crate::auth::permissions::group_rights::Column::GroupId.is_null())
        .exec(&db)
        .await
        .unwrap();
    assert_eq!(held(&signed_in(&db, member).await), 0);
}

/// Two groups under a director, in the 16 384 pairs of masks: the account
/// has every right one of them gives.
async fn two_groups_add_up(db: ADb) {
    put_everyone(&db).await;
    let member = actor(Rank::Member);
    for asked in 0..MASKS {
        let id = i32::from(asked) + 1;
        put_group(&db, id, actor(Rank::Director)).await;
        grant(&db, Holder::Group(id), NOTES, asked, &[]).await;
        join(&db, member, id).await;
    }
    let all = signed_in(&db, member).await;
    for (first, second) in (0..MASKS).flat_map(|a| (0..MASKS).map(move |b| (a, b))) {
        let mut user = all.clone();
        user.groups.retain(|g| {
            let asked = u8::try_from(g.id - 1).unwrap();
            asked == first || asked == second
        });
        assert_eq!(held(&user), first | second, "{first:07b} + {second:07b}");
    }
}

/// The columns of two groups add up too, and an admin manager caps each
/// one: the 64 pairs of a column's rights, both ways.
async fn columns_add_up_and_are_capped(db: ADb) {
    put_everyone(&db).await;
    let member = actor(Rank::Member);
    let manager = actor(Rank::Admin);
    let ticks = |bits: u8| column("title", bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
    let bits_of = |user: &CurrentUser| {
        let columns = user.rights_on(NOTES).columns;
        u8::from(columns.readable().allows("title"))
            | u8::from(columns.can_create("title")) << 1
            | u8::from(columns.can_update("title")) << 2
    };
    for (first, second) in (0..8u8).flat_map(|a| (0..8u8).map(move |b| (a, b))) {
        user_groups::Entity::delete_many().exec(&db).await.unwrap();
        for (id, bits) in [(1, first), (2, second)] {
            put_group(&db, id, actor(Rank::Director)).await;
            grant(&db, Holder::Group(id), NOTES, ALL, &[ticks(bits)]).await;
            join(&db, member, id).await;
        }
        let user = signed_in(&db, member).await;
        assert_eq!(bits_of(&user), first | second, "{first:03b} + {second:03b}");

        put_group(&db, 1, manager).await;
        grant(&db, Holder::Group(1), NOTES, ALL, &[ticks(first)]).await;
        grant(&db, Holder::Account(manager), NOTES, ALL, &[ticks(second)]).await;
        user_groups::Entity::delete_many().exec(&db).await.unwrap();
        join(&db, member, 1).await;
        let user = signed_in(&db, member).await;
        assert_eq!(
            bits_of(&user),
            first & second,
            "{first:03b} under {second:03b}"
        );
    }
}

/// Two groups under two admins, each grid read, update or delete alone or
/// with another: a manager's grid caps his own group, never the other one.
/// A manager who no longer works takes his group with him, and the staff
/// access it gave, the other group staying whole.
async fn each_manager_caps_his_own_group(db: ADb) {
    put_everyone(&db).await;
    let member = actor(Rank::Member);
    let managers = [40, 41];
    let grids = [
        [Crud::Read].as_slice(),
        &[Crud::Update],
        &[Crud::Delete],
        &[Crud::Read, Crud::Create],
        &[Crud::ReadOwn, Crud::UpdateOwn],
    ]
    .map(mask);
    for (id, manager) in [(1, managers[0]), (2, managers[1])] {
        put_account(&db, manager, Rank::Admin, true).await;
        put_group(&db, id, manager).await;
        grant(&db, Holder::Group(id), NOTES, ALL, &every_column(NOTES)).await;
        join(&db, member, id).await;
    }
    // Only the first group opens the admin.
    group::Entity::update_many()
        .col_expr(group::Column::IsStaff, Expr::value(false))
        .filter(group::Column::Id.eq(2))
        .exec(&db)
        .await
        .unwrap();

    let title = [column("title", true, false, false)];
    let body = [column("body", false, false, true)];
    for (first, second) in grids
        .iter()
        .flat_map(|a| grids.iter().map(move |b| (*a, *b)))
    {
        grant(&db, Holder::Account(managers[0]), NOTES, first, &title).await;
        grant(&db, Holder::Account(managers[1]), NOTES, second, &body).await;
        for works in [[true, true], [true, false], [false, true], [false, false]] {
            for (manager, works) in managers.into_iter().zip(works) {
                user::Entity::update_many()
                    .col_expr(user::Column::IsActive, Expr::value(works))
                    .filter(user::Column::Id.eq(pk(manager)))
                    .exec(&db)
                    .await
                    .unwrap();
            }
            let user = signed_in(&db, member).await;
            let who = format!("{first:07b} and {second:07b}, managers active {works:?}");
            let given = |id: i32| {
                let group = user.groups.iter().find(|g| g.id == id);
                loaded(group.and_then(|g| g.permissions.iter().find(|p| p.resource_key == NOTES)))
            };
            let [one, two] = [(works[0], first), (works[1], second)]
                .map(|(works, grid)| if works { capped(ALL, grid) } else { 0 });
            assert_eq!([given(1), given(2)], [one, two], "{who}");
            assert_eq!(held(&user), one | two, "{who}");
            assert_eq!(user.can_access_admin(), works[0], "{who}");
            // Each column opens under its own group's rights: on every row
            // with the full one, on the member's own rows with either.
            let rights = user.rights_on(NOTES);
            for (columns, read, update) in [
                (
                    &rights.columns,
                    has(one, Crud::Read),
                    has(two, Crud::Update),
                ),
                (
                    &rights.own_columns,
                    has(one, Crud::Read) || has(one, Crud::ReadOwn),
                    has(two, Crud::Update) || has(two, Crud::UpdateOwn),
                ),
            ] {
                assert_eq!(columns.readable().allows("title"), read, "{who}");
                assert_eq!(columns.can_update("body"), update, "{who}");
                assert!(!columns.can_update("title"), "{who}");
                assert!(!columns.readable().allows("body"), "{who}");
            }
        }
    }
}

on_every_engine!(
    each_manager_caps_his_own_group,
    a_group_counts_only_with_a_working_manager,
    an_admin_manager_caps_every_group,
    two_groups_add_up,
    columns_add_up_and_are_capped,
);
