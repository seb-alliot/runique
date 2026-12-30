use sea_orm::{ActiveModelTrait, Set};

use super::*;
use crate::auth::permissions::{assemble, group_rights, rights::CrudAction};

fn row(
    key: &str,
    column_name: &str,
    read: bool,
    create: bool,
    update: bool,
) -> group_rights::Model {
    group_rights::Model {
        id: 0,
        group_id: None,
        user_id: None,
        resource_key: key.into(),
        column_name: column_name.into(),
        can_create: create,
        can_read: read,
        can_read_own: false,
        can_update: update,
        can_update_own: false,
        can_delete: column_name.is_empty() && update,
        can_delete_own: false,
    }
}

#[test]
fn a_stored_grid_reads_back_as_it_was_written() {
    let rows = [
        row("notes", "title", true, false, true),
        row("notes", "", true, true, true),
        row("blog", "", true, false, false),
    ];
    assert_eq!(
        describe(&assemble(&rows)),
        "blog (read) | notes (create, read, update, delete; title: read, update)"
    );
}

#[test]
fn a_change_inside_a_table_shows() {
    let before = [row("notes", "", true, false, false)];
    let after = [row("notes", "", true, false, true)];
    assert_ne!(describe(&assemble(&before)), describe(&assemble(&after)));
}

#[test]
fn what_opens_nothing_is_left_out() {
    let grants = [
        Permission {
            resource_key: "ghost".into(),
            crud: CrudAction::default(),
            columns: vec![ColumnRight {
                column_name: "title".into(),
                can_read: true,
                ..Default::default()
            }],
        },
        Permission {
            resource_key: "notes".into(),
            crud: CrudAction {
                can_read: true,
                ..Default::default()
            },
            columns: vec![ColumnRight {
                column_name: "body".into(),
                ..Default::default()
            }],
        },
    ];
    assert_eq!(describe(&grants), "notes (read)");
    assert_eq!(describe(&[]), "");
}

/// The grid read back from the base is the one sent: each table right on
/// its own, a column with a single right kept, one without any left out.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn every_right_of_the_grid_is_written() {
    use crate::auth::gate::test_support::fixtures::pk;
    let (db, actor) = grid_db().await;
    let column = |name: &str, can_read, can_create, can_update| ColumnRight {
        column_name: name.into(),
        can_read,
        can_create,
        can_update,
    };
    let grant = Permission {
        resource_key: "notes".into(),
        crud: CrudAction {
            can_create: true,
            can_read: true,
            can_read_own: true,
            can_update: true,
            can_update_own: true,
            can_delete: true,
            can_delete_own: true,
        },
        columns: vec![
            column("a", false, true, false),
            column("b", false, false, true),
            column("c", true, false, false),
            column("d", false, false, false),
        ],
    };
    set_admin_rights(&actor, pk(33), &[grant], &db)
        .await
        .unwrap();

    let rows = group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(pk(33)))
        .all(&db)
        .await
        .unwrap();
    assert_eq!(
        describe(&assemble(&rows)),
        "notes (create, read, read_own, update, update_own, delete, delete_own; \
             a: create; b: update; c: read)"
    );
    assert_eq!(rows.len(), 4, "the table's row and three columns, not `d`");
}

/// The gate's fixture base with the groups' tables, and the director
/// `boss` (32) who sets the grid of the admin `delegate` (33).
#[cfg(feature = "sqlite")]
async fn grid_db() -> (ADb, CurrentUser) {
    use sea_orm::{ConnectionTrait, Schema};

    use crate::auth::gate::test_support::fixtures::{db, pk};
    let db = db().await;
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    for table in [
        schema.create_table_from_entity(group::Entity),
        schema.create_table_from_entity(group_rights::Entity),
    ] {
        db.execute(&table).await.unwrap();
    }
    let actor = CurrentUser {
        id: pk(32),
        username: "boss".into(),
        rank: Rank::Director,
        groups: Vec::new(),
        rights: Vec::new(),
    };
    (db, actor)
}

/// The rows of group `id`, as the grid reads them.
#[cfg(feature = "sqlite")]
async fn group_grid(db: &ADb, id: i32) -> String {
    let rows = group_rights::Entity::find()
        .filter(group_rights::Column::GroupId.eq(id))
        .all(db)
        .await
        .unwrap();
    describe(&assemble(&rows))
}

/// Taking a right from an admin takes it from the groups he answers for,
/// stored; a table he no longer has leaves them. A group answering to
/// someone else keeps all of its rights.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn a_right_taken_from_an_admin_is_taken_from_his_groups() {
    use crate::auth::gate::test_support::fixtures::pk;
    let (db, actor) = grid_db().await;
    for (id, manager) in [(1, pk(33)), (2, pk(32))] {
        group::ActiveModel {
            id: Set(id),
            name: Set(format!("g{id}")),
            is_staff: Set(false),
            manager_id: Set(manager),
            taken_back_by: Set(None),
            is_active: Set(true),
        }
        .insert(&db)
        .await
        .unwrap();
        for (key, column_name) in [("notes", ""), ("notes", "a"), ("blog", "")] {
            group_rights::ActiveModel {
                group_id: Set(Some(id)),
                user_id: Set(None),
                resource_key: Set(key.into()),
                column_name: Set(column_name.into()),
                can_create: Set(true),
                can_read: Set(true),
                can_read_own: Set(false),
                can_update: Set(true),
                can_update_own: Set(false),
                can_delete: Set(false),
                can_delete_own: Set(false),
                ..Default::default()
            }
            .insert(&db)
            .await
            .unwrap();
        }
    }
    let before = group_grid(&db, 1).await;

    // The admin keeps reading the notes and their column `a`, nothing else.
    let grant = Permission {
        resource_key: "notes".into(),
        crud: CrudAction {
            can_read: true,
            ..Default::default()
        },
        columns: vec![ColumnRight {
            column_name: "a".into(),
            can_read: true,
            ..Default::default()
        }],
    };
    set_admin_rights(&actor, pk(33), &[grant], &db)
        .await
        .unwrap();

    assert_eq!(group_grid(&db, 1).await, "notes (read; a: read)");
    assert_eq!(
        group_grid(&db, 2).await,
        before,
        "another's group untouched"
    );
}

/// The gate keeps the groups' floor even when the page is bypassed: a
/// full right on the groups, for an admin, is refused whole.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn an_admin_never_gets_a_full_right_on_the_groups() {
    use crate::auth::gate::test_support::fixtures::pk;
    let (db, actor) = grid_db().await;
    let grant = |crud: CrudAction| Permission {
        resource_key: resource_key::GROUPS.into(),
        crud,
        columns: Vec::new(),
    };
    let full = grant(CrudAction {
        can_read: true,
        ..Default::default()
    });
    assert!(
        set_admin_rights(&actor, pk(33), &[full], &db)
            .await
            .is_err()
    );
    let floor = grant(CrudAction {
        can_create: true,
        can_read_own: true,
        can_update_own: true,
        can_delete_own: true,
        ..Default::default()
    });
    assert!(
        set_admin_rights(&actor, pk(33), &[floor], &db)
            .await
            .is_ok()
    );
}
