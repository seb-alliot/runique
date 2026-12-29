use std::collections::HashSet;

use sea_orm::{ActiveModelTrait, Set};

use super::*;
use crate::auth::gate::test_support::fixtures::{as_rank, groups_db, manager, pk};

/// A row of `holder` (a group, else an account's grid) on `key`/`column_name`.
async fn row(
    db: &ADb,
    group: Option<i32>,
    user: Option<Pk>,
    key: &str,
    column_name: &str,
    f: [bool; 7],
) {
    group_rights::ActiveModel {
        group_id: Set(group),
        user_id: Set(user),
        resource_key: Set(key.into()),
        column_name: Set(column_name.into()),
        can_create: Set(f[0]),
        can_read: Set(f[1]),
        can_read_own: Set(f[2]),
        can_update: Set(f[3]),
        can_update_own: Set(f[4]),
        can_delete: Set(f[5]),
        can_delete_own: Set(f[6]),
        ..Default::default()
    }
    .insert(db)
    .await
    .unwrap();
}

const ALL: [bool; 7] = [true; 7];
/// A column's rights: read, create, update (the table's other flags unused).
const COLUMN: [bool; 7] = [true, true, false, true, false, false, false];

/// Group 1 (the director's, `pk(32)`) holds every table right on
/// `notes`, every right on its column `a`, and create + read on the groups.
async fn setup() -> ADb {
    let db = groups_db(pk(32)).await;
    row(&db, Some(1), None, "notes", "", ALL).await;
    row(&db, Some(1), None, "notes", "a", COLUMN).await;
    row(
        &db,
        Some(1),
        None,
        resource_key::GROUPS,
        "",
        [true, true, false, false, false, false, false],
    )
    .await;
    db
}

async fn rows_of(db: &ADb, group: Option<i32>, user: Option<Pk>) -> Vec<group_rights::Model> {
    let mut q = group_rights::Entity::find();
    q = match (group, user) {
        (Some(g), _) => q.filter(group_rights::Column::GroupId.eq(g)),
        (_, Some(u)) => q.filter(group_rights::Column::UserId.eq(u)),
        _ => q,
    };
    q.all(db).await.unwrap()
}

fn rights(rows: &[group_rights::Model], key: &str, column_name: &str) -> Vec<&'static str> {
    let Some(r) = rows
        .iter()
        .find(|r| r.resource_key == key && r.column_name == column_name)
    else {
        return Vec::new();
    };
    [
        (r.can_create, "create"),
        (r.can_read, "read"),
        (r.can_read_own, "read_own"),
        (r.can_update, "update"),
        (r.can_update_own, "update_own"),
        (r.can_delete, "delete"),
        (r.can_delete_own, "delete_own"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect()
}

/// Every right the admin lacks is at stake, table and column, each named
/// once; a full right on the groups is at stake but can't be kept.
#[tokio::test]
async fn every_right_the_receiver_lacks_is_at_stake() {
    let db = setup().await;
    let plan = plan(&as_rank(32, Rank::Director), 1, pk(33), &db)
        .await
        .unwrap();
    let named: Vec<String> = plan
        .lines
        .iter()
        .map(|l| {
            format!(
                "{}.{}.{}:{}",
                l.resource_key,
                l.column_name,
                l.right.name(),
                l.keepable
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            "groups..create:true",
            "groups..read:false",
            "notes..create:true",
            "notes..read:true",
            "notes..read_own:true",
            "notes..update:true",
            "notes..update_own:true",
            "notes..delete:true",
            "notes..delete_own:true",
            "notes.a.read:true",
            "notes.a.create:true",
            "notes.a.update:true",
        ]
    );
    assert_eq!(plan.losses, shown_of(&plan.lines));
    assert!(plan.losses.contains("notes.a.update"));
}

/// Every right kept goes to the admin's grid and stays with the group;
/// the full right on the groups is lost all the same.
#[tokio::test]
async fn the_rights_kept_go_to_the_receiver_and_stay() {
    let db = setup().await;
    let boss = as_rank(32, Rank::Director);
    let plan = plan(&boss, 1, pk(33), &db).await.unwrap();
    let keep: HashSet<usize> = (0..plan.lines.len())
        .filter(|&i| plan.lines[i].keepable)
        .collect();
    let done = transfer_group(&boss, 1, pk(33), &plan.losses, &keep, &db)
        .await
        .unwrap();
    assert!(matches!(done, Transfer::Done));
    assert_eq!(manager(&db).await, pk(33));

    let group = rows_of(&db, Some(1), None).await;
    assert_eq!(rights(&group, "notes", "").len(), 7);
    assert_eq!(rights(&group, "notes", "a"), ["create", "read", "update"]);
    assert_eq!(rights(&group, resource_key::GROUPS, ""), ["create"]);
    let grid = rows_of(&db, None, Some(pk(33))).await;
    assert_eq!(rights(&grid, "notes", "").len(), 7);
    assert_eq!(rights(&grid, "notes", "a"), ["create", "read", "update"]);
    assert_eq!(rights(&grid, resource_key::GROUPS, ""), ["create"]);
}

/// Nothing kept: the group loses all the admin lacks, his grid unchanged.
#[tokio::test]
async fn nothing_kept_loses_everything_at_stake() {
    let db = setup().await;
    row(
        &db,
        None,
        Some(pk(33)),
        "notes",
        "",
        [false, true, false, false, false, false, false],
    )
    .await;
    let boss = as_rank(32, Rank::Director);
    let plan = plan(&boss, 1, pk(33), &db).await.unwrap();
    // What his grid covers is not at stake: `read` and `read_own` on the
    // table, nothing else, the column's rights included.
    let at_stake = |key: &str, column_name: &str, right: &str| {
        plan.lines.iter().any(|l| {
            l.resource_key == key && l.column_name == column_name && l.right.name() == right
        })
    };
    assert!(!at_stake("notes", "", "read") && !at_stake("notes", "", "read_own"));
    assert!(at_stake("notes", "", "update") && at_stake("notes", "a", "read"));
    assert_eq!(plan.lines.len(), 10);
    transfer_group(&boss, 1, pk(33), &plan.losses, &HashSet::new(), &db)
        .await
        .unwrap();
    let group = rows_of(&db, Some(1), None).await;
    // `read` covers `read_own`: both stay.
    assert_eq!(
        rights(&group, "notes", ""),
        ["read", "read_own"],
        "what he covered stays"
    );
    assert!(rights(&group, resource_key::GROUPS, "").is_empty());
    let grid = rows_of(&db, None, Some(pk(33))).await;
    assert_eq!(rights(&grid, "notes", ""), ["read"]);
    assert_eq!(grid.len(), 1);
}

/// The losses shown for another receiver don't confirm this one; a line
/// not at stake, or not keepable, refuses the whole.
#[tokio::test]
async fn a_transfer_goes_through_for_its_own_lines_only() {
    let db = setup().await;
    let boss = as_rank(32, Rank::Director);
    let other = plan(&boss, 1, pk(30), &db).await.unwrap();
    assert!(other.lines.is_empty(), "the superuser covers everything");
    let changed = transfer_group(&boss, 1, pk(33), &other.losses, &HashSet::new(), &db)
        .await
        .unwrap();
    assert!(matches!(changed, Transfer::Changed));
    assert_eq!(manager(&db).await, pk(32));

    let plan = plan(&boss, 1, pk(33), &db).await.unwrap();
    let locked = plan.lines.iter().position(|l| !l.keepable).unwrap();
    for keep in [HashSet::from([locked]), HashSet::from([plan.lines.len()])] {
        assert!(
            transfer_group(&boss, 1, pk(33), &plan.losses, &keep, &db)
                .await
                .is_err()
        );
    }
    assert_eq!(manager(&db).await, pk(32));
}

/// Below director nobody transfers; nor to the manager in place;
/// to a superuser the group stays whole.
#[tokio::test]
async fn a_transfer_needs_a_director_and_a_new_receiver() {
    let db = setup().await;
    assert!(
        plan(&as_rank(33, Rank::Admin), 1, pk(30), &db)
            .await
            .is_err()
    );
    let boss = as_rank(32, Rank::Director);
    assert!(plan(&boss, 1, pk(32), &db).await.is_err());
    transfer_group(&boss, 1, pk(30), "", &HashSet::new(), &db)
        .await
        .unwrap();
    assert_eq!(manager(&db).await, pk(30));
    assert_eq!(
        rights(&rows_of(&db, Some(1), None).await, "notes", "").len(),
        7
    );
}

/// The transfer's history row tells the rights' before and after only
/// when they changed.
#[tokio::test]
async fn the_history_tells_the_rights_only_when_they_changed() {
    use crate::auth::history;
    let summary = |db: ADb| async move {
        history::Entity::find()
            .filter(history::Column::Action.eq("transfer"))
            .one(&db)
            .await
            .unwrap()
            .unwrap()
            .summary
            .unwrap_or_default()
    };
    let boss = as_rank(32, Rank::Director);
    let db = setup().await;
    let plan = plan(&boss, 1, pk(33), &db).await.unwrap();
    transfer_group(&boss, 1, pk(33), &plan.losses, &HashSet::new(), &db)
        .await
        .unwrap();
    assert!(summary(db).await.contains("rights"), "reduced");

    let db = setup().await;
    transfer_group(&boss, 1, pk(30), "", &HashSet::new(), &db)
        .await
        .unwrap();
    let whole = summary(db).await;
    assert!(
        whole.contains("manager") && !whole.contains("rights"),
        "{whole}"
    );
}

/// A stored row is rewritten as it is, its holder included: the account's
/// for a grid, the group's for a group's row.
#[test]
fn a_row_is_rewritten_with_its_holder() {
    let stored = |group_id, user_id| group_rights::Model {
        id: 9,
        group_id,
        user_id,
        resource_key: "notes".into(),
        column_name: "title".into(),
        can_create: true,
        can_read: false,
        can_read_own: true,
        can_update: false,
        can_update_own: true,
        can_delete: false,
        can_delete_own: true,
    };
    let account_row = fresh(&stored(None, Some(pk(33))));
    assert_eq!(account_row.group_id, Set(None));
    assert_eq!(account_row.user_id, Set(Some(pk(33))));
    let group_row = fresh(&stored(Some(4), None));
    assert_eq!(group_row.group_id, Set(Some(4)));
    assert_eq!(group_row.user_id, Set(None));
    assert_eq!(group_row.id, ActiveValue::NotSet, "a new row, not row 9");
    assert_eq!(group_row.resource_key, Set("notes".to_string()));
    assert_eq!(group_row.column_name, Set("title".to_string()));
    assert_eq!(group_row.can_create, Set(true));
    assert_eq!(group_row.can_read, Set(false));
    assert_eq!(group_row.can_read_own, Set(true));
    assert_eq!(group_row.can_update, Set(false));
    assert_eq!(group_row.can_update_own, Set(true));
    assert_eq!(group_row.can_delete, Set(false));
    assert_eq!(group_row.can_delete_own, Set(true));
}
