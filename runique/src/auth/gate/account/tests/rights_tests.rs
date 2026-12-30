use sea_orm::{PaginatorTrait, QueryOrder};

use super::*;
use crate::auth::{
    gate::test_support::fixtures::{account, as_rank, groups_db, pk},
    history,
    permissions::{assemble, group_rights, rights::CrudAction},
};

const RIGHTS: usize = 7;
/// For each table right, the full right that covers it when it is an `_own`
/// one, in the order of `Crud::ALL`.
const COVERED_BY: [Option<usize>; RIGHTS] = [None, None, Some(1), None, Some(3), None, Some(5)];

fn ticks(mask: u8) -> [bool; RIGHTS] {
    std::array::from_fn(|i| ((mask >> i) & 1) == 1)
}

fn table_rights(mask: u8) -> CrudAction {
    let mut ticked = ticks(mask).into_iter();
    CrudAction::from_fn(|_| ticked.next() == Some(true))
}

/// A column asked for or held, `mask` being read, create, update.
fn column(name: &str, mask: u8) -> ColumnRight {
    let [can_read, can_create, can_update, ..] = ticks(mask);
    ColumnRight {
        column_name: name.into(),
        can_read,
        can_create,
        can_update,
    }
}

/// A table asked for or held.
fn table(key: &str, rights: u8, columns: Vec<ColumnRight>) -> Permission {
    Permission {
        resource_key: key.into(),
        crud: table_rights(rights),
        columns,
    }
}

// ── covered ──────────────────────────────────────────────────────────────

/// Every table right, held or not, in every combination: a ticked right
/// must be held, a full right covering its `_own` one and never the
/// other way round; a right not ticked asks nothing.
#[test]
fn a_table_is_covered_exactly_when_each_ticked_right_is_held() {
    for asked in 0..128u8 {
        for holds in 0..128u8 {
            let (a, h) = (ticks(asked), ticks(holds));
            let expected =
                (0..RIGHTS).all(|i| !a[i] || h[i] || COVERED_BY[i].is_some_and(|full| h[full]));
            assert_eq!(
                covered(
                    &table("notes", asked, vec![]),
                    &[table("notes", holds, vec![])]
                ),
                expected,
                "asked {asked:07b}, held {holds:07b}"
            );
        }
    }
}

#[test]
fn a_full_right_covers_its_own_one_and_an_own_right_never_covers_the_full() {
    let read = 0b0000_0010;
    let read_own = 0b0000_0100;
    let update = 0b0000_1000;
    let update_own = 0b0001_0000;
    let delete = 0b0010_0000;
    let delete_own = 0b0100_0000;
    for (full, own) in [(read, read_own), (update, update_own), (delete, delete_own)] {
        assert!(covered(
            &table("notes", own, vec![]),
            &[table("notes", full, vec![])]
        ));
        assert!(covered(
            &table("notes", own, vec![]),
            &[table("notes", own, vec![])]
        ));
        assert!(covered(
            &table("notes", full, vec![]),
            &[table("notes", full, vec![])]
        ));
        assert!(!covered(
            &table("notes", full, vec![]),
            &[table("notes", own, vec![])]
        ));
        assert!(!covered(
            &table("notes", own, vec![]),
            &[table("notes", 0, vec![])]
        ));
    }
    assert!(
        !covered(
            &table("notes", update_own, vec![]),
            &[table("notes", read, vec![])]
        ),
        "a right of another kind covers nothing"
    );
}

#[test]
fn a_table_nobody_holds_is_covered_only_when_nothing_is_asked() {
    assert!(covered(&table("notes", 0, vec![]), &[]));
    assert!(covered(&table("notes", 0, vec![column("a", 0)]), &[]));
    assert!(!covered(&table("notes", 0b10, vec![]), &[]));
    let other = table("blog", 0b111_1111, vec![]);
    assert!(!covered(
        &table("notes", 0b10, vec![]),
        std::slice::from_ref(&other)
    ));
    let none = table("notes", 0, vec![]);
    let all = table("blog", 0b111_1111, vec![]);
    assert!(!covered(
        &table("notes", 0b10, vec![]),
        &[none.clone(), all.clone()]
    ));
    assert!(!covered(
        &table("notes", 0b10, vec![]),
        &[all.clone(), none]
    ));
    let notes = table("notes", 0b10, vec![]);
    assert!(covered(&table("notes", 0b10, vec![]), &[all, notes]));
}

/// A column asks its table's right and its own: one asked column, held or
/// not, in every combination, under a table right that is held.
#[test]
fn a_column_is_covered_exactly_when_the_holder_has_it_with_each_ticked_right() {
    for asked in 0..8u8 {
        let asks = [column("title", asked)];
        let none_held = covered(
            &table("notes", 0, asks.to_vec()),
            &[table("notes", 0, vec![])],
        );
        assert_eq!(none_held, asked == 0, "asked {asked:03b}, column not held");
        for holds in 0..8u8 {
            let expected = (asked & !holds) == 0;
            let holder = table("notes", 0, vec![column("title", holds)]);
            assert_eq!(
                covered(
                    &table("notes", 0, asks.to_vec()),
                    std::slice::from_ref(&holder)
                ),
                expected,
                "asked {asked:03b}, held {holds:03b}"
            );
        }
    }
}

#[test]
fn a_column_is_looked_up_by_its_name_alone() {
    let asks = table("notes", 0, vec![column("title", 0b111)]);
    let other = table("notes", 0, vec![column("body", 0b111)]);
    assert!(!covered(&asks, std::slice::from_ref(&other)));
    let both = table("notes", 0, vec![column("body", 0), column("title", 0b111)]);
    assert!(covered(&asks, std::slice::from_ref(&both)));
}

#[test]
fn every_asked_column_must_be_held() {
    let asks = table(
        "notes",
        0,
        vec![column("title", 0b001), column("body", 0b100)],
    );
    let full = table(
        "notes",
        0,
        vec![column("title", 0b001), column("body", 0b100)],
    );
    assert!(covered(&asks, std::slice::from_ref(&full)));
    let wrong_right = table(
        "notes",
        0,
        vec![column("title", 0b001), column("body", 0b011)],
    );
    assert!(!covered(&asks, std::slice::from_ref(&wrong_right)));
    let missing = table("notes", 0, vec![column("title", 0b001)]);
    assert!(!covered(&asks, std::slice::from_ref(&missing)));
    let first_missing = table("notes", 0, vec![column("body", 0b100)]);
    assert!(!covered(&asks, std::slice::from_ref(&first_missing)));
}

/// Both the table's rights and the columns' must be held.
#[test]
fn the_table_and_its_columns_are_both_needed() {
    let read = 0b10;
    let asks = table("notes", read, vec![column("title", 0b001)]);
    let both = table("notes", read, vec![column("title", 0b001)]);
    assert!(covered(&asks, std::slice::from_ref(&both)));
    let table_only = table("notes", read, vec![]);
    assert!(
        !covered(&asks, std::slice::from_ref(&table_only)),
        "column missing"
    );
    let column_only = table("notes", 0, vec![column("title", 0b001)]);
    assert!(
        !covered(&asks, std::slice::from_ref(&column_only)),
        "table right missing"
    );
}

// ── keeps_group_floor ────────────────────────────────────────────────────

#[test]
fn on_the_groups_only_the_admin_floor_rights_are_kept_to() {
    for mask in 0..128u8 {
        let t = table_rights(mask);
        let grant = table(resource_key::GROUPS, mask, vec![]);
        assert_eq!(
            keeps_group_floor(&grant),
            !(t.can_read || t.can_update || t.can_delete),
            "{mask:07b}"
        );
        let elsewhere = table("notes", mask, vec![]);
        assert!(keeps_group_floor(&elsewhere), "{mask:07b} on another table");
    }
    for right in ADMIN_GROUP_RIGHTS {
        let mut grant = table(resource_key::GROUPS, 0, vec![]);
        match right {
            Crud::Create => grant.crud.can_create = true,
            Crud::ReadOwn => grant.crud.can_read_own = true,
            Crud::UpdateOwn => grant.crud.can_update_own = true,
            Crud::DeleteOwn => grant.crud.can_delete_own = true,
            other => panic!("{other:?}"),
        }
        assert!(keeps_group_floor(&grant), "{right:?}");
    }
}

async fn grid_count(db: &ADb, target: u8) -> u64 {
    group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(pk(target)))
        .count(db)
        .await
        .unwrap()
}

/// Whatever single full right on the groups, refused whole, nothing
/// written; the same right on another table goes through.
#[tokio::test]
async fn an_admin_is_never_given_read_update_or_delete_on_the_groups() {
    let db = groups_db(pk(32)).await;
    let boss = as_rank(32, Rank::Director);
    for right in [0b010, 0b1000, 0b10_0000] {
        let grant = table(resource_key::GROUPS, right, vec![]);
        assert!(
            set_admin_rights(&boss, pk(33), &[grant], &db)
                .await
                .is_err(),
            "{right:07b}"
        );
        assert_eq!(grid_count(&db, 33).await, 0, "{right:07b}: nothing written");
    }
    let elsewhere = table("notes", 0b10_1010, vec![]);
    set_admin_rights(&boss, pk(33), &[elsewhere], &db)
        .await
        .unwrap();
    assert_eq!(grid_count(&db, 33).await, 1);
}

// ── may_set ──────────────────────────────────────────────────────────────

#[test]
fn only_a_director_or_above_sets_the_grid_of_another_admin() {
    let ranks = [Rank::Member, Rank::Admin, Rank::Director, Rank::Superuser];
    for actor_rank in ranks {
        for target_rank in ranks {
            for own in [false, true] {
                let actor = as_rank(40, actor_rank);
                let target = account(if own { 40 } else { 41 }, target_rank);
                let expected = actor_rank >= Rank::Director && !own && target_rank == Rank::Admin;
                assert_eq!(
                    may_set(&actor, &target).is_ok(),
                    expected,
                    "{actor_rank:?} on {target_rank:?}, own account: {own}"
                );
            }
        }
    }
}

#[tokio::test]
async fn a_grid_is_refused_to_the_wrong_actor_and_the_wrong_target_without_a_trace() {
    let db = groups_db(pk(32)).await;
    let grant = table("notes", 0b10, vec![]);
    let admin = as_rank(33, Rank::Admin);
    assert!(
        set_admin_rights(&admin, pk(33), std::slice::from_ref(&grant), &db)
            .await
            .is_err(),
        "an admin on himself"
    );
    let boss = as_rank(32, Rank::Director);
    for target in [30, 31, 32] {
        assert!(
            set_admin_rights(&boss, pk(target), std::slice::from_ref(&grant), &db)
                .await
                .is_err(),
            "target {target} is not an admin"
        );
    }
    let member = as_rank(31, Rank::Member);
    assert!(
        set_admin_rights(&member, pk(33), std::slice::from_ref(&grant), &db)
            .await
            .is_err()
    );
    assert_eq!(group_rights::Entity::find().count(&db).await.unwrap(), 0);
    assert_eq!(history::Entity::find().count(&db).await.unwrap(), 0);

    set_admin_rights(&boss, pk(33), std::slice::from_ref(&grant), &db)
        .await
        .unwrap();
    assert_eq!(grid_count(&db, 33).await, 1);
    let su = as_rank(30, Rank::Superuser);
    set_admin_rights(&su, pk(33), &[], &db).await.unwrap();
    assert_eq!(grid_count(&db, 33).await, 0, "the superuser sets it too");
}

/// Past `ROWS_PER_INSERT`, the grid takes several inserts: none is lost.
#[tokio::test]
async fn a_grid_larger_than_one_insert_is_stored_whole() {
    let db = groups_db(pk(32)).await;
    let boss = as_rank(32, Rank::Director);
    // The table's row, then its columns: exactly one insert, then one more.
    for columns in [
        crate::auth::history::ROWS_PER_INSERT - 1,
        crate::auth::history::ROWS_PER_INSERT,
    ] {
        let ticked = (0..columns)
            .map(|n| column(&format!("c{n}"), 0b001))
            .collect();
        let grant = table("notes", 0b0000_0010, ticked);
        set_admin_rights(&boss, pk(33), std::slice::from_ref(&grant), &db)
            .await
            .unwrap();
        assert_eq!(grid_count(&db, 33).await, columns as u64 + 1);
    }
}

fn mixed_grants() -> Vec<Permission> {
    vec![
        table(
            "notes",
            0b0000_0110,
            vec![
                column("r", 0b001),
                column("c", 0b010),
                column("u", 0b100),
                column("none", 0),
            ],
        ),
        table("ghost", 0, vec![column("title", 0b111)]),
    ]
}

// ── set_group_rights ─────────────────────────────────────────────────────

async fn group_grid_rows(db: &ADb) -> Vec<group_rights::Model> {
    group_rights::Entity::find()
        .filter(group_rights::Column::GroupId.eq(1))
        .order_by_asc(group_rights::Column::Id)
        .all(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_director_writes_a_groups_grid_and_replaces_it_whole() {
    let db = groups_db(pk(33)).await;
    let boss = as_rank(32, Rank::Director);
    set_group_rights(&boss, 1, &mixed_grants(), &db)
        .await
        .unwrap();

    let rows = group_grid_rows(&db).await;
    assert_eq!(rows.len(), 4);
    assert!(
        rows.iter()
            .all(|r| r.group_id == Some(1) && r.user_id.is_none())
    );
    assert_eq!(
        describe(&assemble(&rows)),
        "notes (read, read_own; c: create; r: read; u: update)"
    );

    set_group_rights(&boss, 1, &[], &db).await.unwrap();
    assert!(group_grid_rows(&db).await.is_empty());
    let traces = history::Entity::find()
        .filter(history::Column::Action.eq("rights"))
        .count(&db)
        .await
        .unwrap();
    assert_eq!(traces, 2);
}

#[tokio::test]
async fn the_superuser_sets_a_group_and_a_missing_group_is_refused() {
    let db = groups_db(pk(33)).await;
    let su = as_rank(30, Rank::Superuser);
    set_group_rights(&su, 1, &mixed_grants(), &db)
        .await
        .unwrap();
    assert_eq!(group_grid_rows(&db).await.len(), 4);
    assert!(
        set_group_rights(&su, 99, &mixed_grants(), &db)
            .await
            .is_err()
    );
    assert_eq!(
        group_grid_rows(&db).await.len(),
        4,
        "the missing group changed nothing"
    );
}

#[tokio::test]
async fn the_framework_tables_are_never_given_to_a_group() {
    let db = groups_db(pk(33)).await;
    let boss = as_rank(32, Rank::Director);
    for key in resource_key::FRAMEWORK_KEYS {
        let grants = [table(key, 0b10, vec![])];
        assert!(
            set_group_rights(&boss, 1, &grants, &db).await.is_err(),
            "{key}"
        );
    }
    let mixed = [
        table("notes", 0b10, vec![]),
        table(resource_key::USERS, 0b10, vec![]),
    ];
    assert!(set_group_rights(&boss, 1, &mixed, &db).await.is_err());
    assert!(group_grid_rows(&db).await.is_empty(), "refused whole");
}

fn delegated_admin(own_groups_right: bool) -> CurrentUser {
    let mut admin = as_rank(33, Rank::Admin);
    let mut notes = Permission::zeroed("notes".into());
    notes.crud.can_read = true;
    notes.columns = vec![column("title", 0b001)];
    admin.rights = vec![notes];
    if own_groups_right {
        let mut groups = Permission::zeroed(resource_key::GROUPS.into());
        groups.crud.can_update_own = true;
        admin.rights.push(groups);
    }
    admin
}

/// An admin gives a group only what his own grid holds, and only to a
/// group he answers for.
#[tokio::test]
async fn an_admin_gives_a_group_only_what_he_holds() {
    let db = groups_db(pk(33)).await;
    let admin = delegated_admin(true);
    let within = table("notes", 0b10, vec![column("title", 0b001)]);
    set_group_rights(&admin, 1, std::slice::from_ref(&within), &db)
        .await
        .unwrap();
    assert_eq!(group_grid_rows(&db).await.len(), 2);

    let beyond = [
        table("notes", 0b1010, vec![]),
        table("notes", 0b10, vec![column("title", 0b011)]),
        table("notes", 0b10, vec![column("body", 0b001)]),
        table("blog", 0b10, vec![]),
        table("blog", 0, vec![column("title", 0b001)]),
    ];
    for grants in beyond {
        assert!(
            set_group_rights(&admin, 1, std::slice::from_ref(&grants), &db)
                .await
                .is_err(),
            "{grants:?}"
        );
        assert_eq!(group_grid_rows(&db).await.len(), 2, "the grid is as it was");
    }
    let two_tables = [within.clone(), table("blog", 0b10, vec![])];
    assert!(set_group_rights(&admin, 1, &two_tables, &db).await.is_err());
    assert_eq!(group_grid_rows(&db).await.len(), 2);
}

#[tokio::test]
async fn an_admin_sets_neither_another_ones_group_nor_one_without_the_groups_right() {
    let within = table("notes", 0b10, vec![]);

    let db = groups_db(pk(32)).await;
    let admin = delegated_admin(true);
    assert!(
        set_group_rights(&admin, 1, std::slice::from_ref(&within), &db)
            .await
            .is_err(),
        "the group answers to the director"
    );
    assert!(group_grid_rows(&db).await.is_empty());

    let db = groups_db(pk(33)).await;
    let without = delegated_admin(false);
    assert!(
        set_group_rights(&without, 1, std::slice::from_ref(&within), &db)
            .await
            .is_err(),
        "no update right on the groups"
    );
    let member = as_rank(31, Rank::Member);
    assert!(
        set_group_rights(&member, 1, std::slice::from_ref(&within), &db)
            .await
            .is_err()
    );
    assert!(group_grid_rows(&db).await.is_empty());
}

/// Only an admin is held to his own grid: a director gives what he likes.
#[tokio::test]
async fn a_director_is_not_held_to_a_grid() {
    let db = groups_db(pk(33)).await;
    let boss = as_rank(32, Rank::Director);
    let grants = [table("blog", 0b111_1111, vec![column("title", 0b111)])];
    set_group_rights(&boss, 1, &grants, &db).await.unwrap();
    assert_eq!(group_grid_rows(&db).await.len(), 2);
}
