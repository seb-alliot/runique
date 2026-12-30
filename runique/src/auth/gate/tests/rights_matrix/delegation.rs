//! What an admin passes on: the grid of his groups, what a smaller grid
//! takes back from them, a group handed to another manager.
use std::collections::HashSet;

use sea_orm::EntityTrait;

use super::{
    expected::{ALL, MASKS, capped, mask},
    on_every_engine,
    subject::{
        Holder, NOTES, actor, column, every_column, grant, put_everyone, put_group, signed_in,
        stored,
    },
};
use crate::{
    aliases::ADb,
    auth::{
        gate::{
            account::{
                group_transfer::{Transfer, plan, transfer_group},
                rights_grid::{set_admin_rights, set_group_rights},
            },
            test_support::fixtures::{manager, pk},
        },
        model_meta::ModelMeta,
        permissions::{
            ColumnRight, Permission, group, group_rights,
            rank::Rank,
            rights::{Crud, CrudAction},
        },
    },
};

const GROUPS: &str = group::Entity::KEY;

fn asked(key: &str, rights: u8) -> Permission {
    Permission {
        resource_key: key.into(),
        crud: CrudAction::from_fn(|right| super::expected::has(rights, right)),
        columns: Vec::new(),
    }
}

/// An admin's 128 grids, each asked for every single right, for its own
/// mask and for everything: a group gets what its manager covers, or the
/// whole is refused and the group keeps what it had.
async fn an_admin_gives_what_he_holds(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    let own_groups = mask(&[Crud::UpdateOwn]);
    grant(
        &db,
        Holder::Account(n),
        GROUPS,
        own_groups,
        &every_column(GROUPS),
    )
    .await;
    put_group(&db, 1, n).await;
    for held in 0..MASKS {
        grant(&db, Holder::Account(n), NOTES, held, &[]).await;
        let user = signed_in(&db, n).await;
        let single = Crud::ALL.map(|right| mask(&[right]));
        for wanted in single.into_iter().chain([held, ALL, 0]) {
            let who = format!("{held:07b} gives {wanted:07b}");
            let before = stored(&db, Holder::Group(1), NOTES).await;
            let done = set_group_rights(&user, 1, &[asked(NOTES, wanted)], &db).await;
            let covered = capped(wanted, held) == wanted;
            assert_eq!(done.is_ok(), covered, "{who}");
            let after = stored(&db, Holder::Group(1), NOTES).await;
            assert_eq!(after, if covered { wanted } else { before }, "{who}");
        }
    }
}

/// The same on a column: the 64 pairs of what he holds and what he gives.
async fn an_admin_gives_the_columns_he_holds(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    let own_groups = mask(&[Crud::UpdateOwn]);
    grant(
        &db,
        Holder::Account(n),
        GROUPS,
        own_groups,
        &every_column(GROUPS),
    )
    .await;
    put_group(&db, 1, n).await;
    for (held, wanted) in (0..8u8).flat_map(|a| (0..8u8).map(move |b| (a, b))) {
        let title = column("title", held & 1 != 0, held & 2 != 0, held & 4 != 0);
        grant(&db, Holder::Account(n), NOTES, ALL, &[title]).await;
        let user = signed_in(&db, n).await;
        let mut ask = asked(NOTES, ALL);
        ask.columns.push(ColumnRight {
            column_name: "title".into(),
            can_read: wanted & 1 != 0,
            can_create: wanted & 2 != 0,
            can_update: wanted & 4 != 0,
        });
        let done = set_group_rights(&user, 1, &[ask], &db).await;
        assert_eq!(
            done.is_ok(),
            wanted & !held == 0,
            "{held:03b} gives {wanted:03b}"
        );
    }
}

/// An admin's grid cut to each of the 128 masks: his group keeps in the
/// database what the new grid covers, and gets nothing back when he does.
async fn a_smaller_grid_cuts_the_groups_for_good(db: ADb) {
    put_everyone(&db).await;
    let n = actor(Rank::Admin);
    let director = signed_in(&db, actor(Rank::Director)).await;
    put_group(&db, 1, n).await;
    put_group(&db, 2, actor(Rank::Director)).await;
    grant(&db, Holder::Group(2), NOTES, ALL, &[]).await;
    for grid in 0..MASKS {
        grant(&db, Holder::Group(1), NOTES, ALL, &[]).await;
        for step in [grid, ALL] {
            set_admin_rights(&director, pk(n), &[asked(NOTES, step)], &db)
                .await
                .unwrap();
            assert_eq!(stored(&db, Holder::Account(n), NOTES).await, step);
            assert_eq!(
                stored(&db, Holder::Group(1), NOTES).await,
                capped(ALL, grid),
                "grid {grid:07b} then {step:07b}"
            );
        }
        assert_eq!(
            stored(&db, Holder::Group(2), NOTES).await,
            ALL,
            "not his group"
        );
    }
}

/// A group that holds everything, handed to an admin holding each of the
/// 128 masks, the rights at stake dropped, then kept.
async fn a_transfer_follows_the_receivers_grid(db: ADb) {
    put_everyone(&db).await;
    let to = actor(Rank::Admin);
    let director = signed_in(&db, actor(Rank::Director)).await;
    for grid in 0..MASKS {
        for keeps in [false, true] {
            let who = format!("grid {grid:07b}, kept {keeps}");
            group::Entity::delete_many().exec(&db).await.unwrap();
            put_group(&db, 1, actor(Rank::Director)).await;
            grant(&db, Holder::Group(1), NOTES, ALL, &[]).await;
            grant(&db, Holder::Account(to), NOTES, grid, &[]).await;

            let shown = plan(&director, 1, pk(to), &*db).await.unwrap();
            let lost = ALL & !capped(ALL, grid);
            assert_eq!(shown.lines.len(), lost.count_ones() as usize, "{who}");
            let keep: HashSet<usize> = match keeps {
                true => (0..shown.lines.len()).collect(),
                false => HashSet::new(),
            };
            let done = transfer_group(&director, 1, pk(to), &shown.losses, &keep, &db)
                .await
                .unwrap();
            assert!(matches!(done, Transfer::Done), "{who}");
            assert_eq!(manager(&db).await, pk(to), "{who}");
            let (group, account) = match keeps {
                true => (ALL, grid | lost),
                false => (capped(ALL, grid), grid),
            };
            assert_eq!(
                stored(&db, Holder::Group(1), NOTES).await,
                group,
                "{who}: group"
            );
            assert_eq!(
                stored(&db, Holder::Account(to), NOTES).await,
                account,
                "{who}: admin"
            );
        }
    }
}

/// Below a director nobody hands a group over, his own included.
async fn a_transfer_needs_a_director(db: ADb) {
    put_everyone(&db).await;
    let admin = actor(Rank::Admin);
    grant(
        &db,
        Holder::Account(admin),
        GROUPS,
        ALL,
        &every_column(GROUPS),
    )
    .await;
    put_group(&db, 1, admin).await;
    for rank in [Rank::Member, Rank::Admin] {
        let user = signed_in(&db, actor(rank)).await;
        let to = pk(super::subject::FULL_ADMIN);
        let done = transfer_group(&user, 1, to, "", &HashSet::new(), &db).await;
        assert!(done.is_err(), "{rank:?}");
        assert_eq!(manager(&db).await, pk(admin), "{rank:?}");
    }
}

/// A right a group no longer has leaves no row behind.
async fn an_emptied_grid_leaves_no_row(db: ADb) {
    put_everyone(&db).await;
    let director = signed_in(&db, actor(Rank::Director)).await;
    put_group(&db, 1, actor(Rank::Director)).await;
    group_rights::Entity::delete_many().exec(&db).await.unwrap();
    for rights in 1..MASKS {
        for (step, rows) in [(rights, 1), (0, 0)] {
            set_group_rights(&director, 1, &[asked(NOTES, step)], &db)
                .await
                .unwrap();
            let left = group_rights::Entity::find().all(&db).await.unwrap();
            assert_eq!(left.len(), rows, "{rights:07b} then {step:07b}");
        }
    }
}

on_every_engine!(
    an_admin_gives_what_he_holds,
    an_admin_gives_the_columns_he_holds,
    a_smaller_grid_cuts_the_groups_for_good,
    a_transfer_follows_the_receivers_grid,
    a_transfer_needs_a_director,
    an_emptied_grid_leaves_no_row,
);
