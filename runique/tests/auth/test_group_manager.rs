//! What a group's manager does to its rights, as `load_user_groups` loads
//! them: a director leaves them whole, an admin caps them to his own grid,
//! and an inactive or member manager, or a deactivated group, gives
//! nothing at all.
use runique::{
    auth::permissions::{Group, load_user_groups},
    sea_orm::DatabaseConnection,
};

use crate::helpers::{
    db, framework_tables,
    pk::{pk, pk_sql_literal},
};

/// Account 1 in group 1, answered for by account 2 whose flags are
/// `(is_active, is_director, is_admin)`. The group grants every right on
/// `articles` and reading `commandes`.
async fn setup(manager: (u8, u8, u8), group_active: bool) -> DatabaseConnection {
    let conn = db::fresh_db().await;
    for ddl in [
        framework_tables::USERS_DDL,
        framework_tables::GROUPS_DDL,
        framework_tables::RIGHTS_DDL,
        framework_tables::USERS_GROUPS_DDL,
    ] {
        db::exec(&conn, ddl).await;
    }
    let (member, resp) = (pk_sql_literal(1), pk_sql_literal(2));
    let (active, director, admin) = manager;
    db::exec(
        &conn,
        &format!(
            "INSERT INTO eihwaz_users (id, username, email, password, is_active, is_director, is_admin) VALUES \
             ({member}, 'membre', 'membre@example.com', 'x', 1, 0, 0), \
             ({resp}, 'resp', 'resp@example.com', 'x', {active}, {director}, {admin})"
        ),
    )
    .await;
    db::exec(
        &conn,
        &format!(
            "INSERT INTO eihwaz_groups (id, name, is_active, manager_id) \
             VALUES (1, 'redacteurs', {}, {resp})",
            u8::from(group_active)
        ),
    )
    .await;
    db::exec(
        &conn,
        "INSERT INTO eihwaz_rights (group_id, resource_key, can_create, can_read, \
         can_read_own, can_update, can_update_own, can_delete, can_delete_own) VALUES \
         (1, 'articles', 1, 1, 1, 1, 1, 1, 1), (1, 'commandes', 0, 1, 0, 0, 0, 0, 0)",
    )
    .await;
    db::exec(
        &conn,
        &format!("INSERT INTO eihwaz_users_groups (user_id, group_id) VALUES ({member}, 1)"),
    )
    .await;
    conn
}

async fn groups(conn: &DatabaseConnection) -> Vec<Group> {
    load_user_groups(conn, pk(1)).await
}

#[tokio::test]
async fn a_director_leaves_his_group_whole() {
    let conn = setup((1, 1, 0), true).await;
    let groups = groups(&conn).await;
    assert_eq!(groups.len(), 1);
    let articles = &groups[0].permissions[0];
    assert!(articles.crud.can_create && articles.crud.can_update && articles.crud.can_delete);
    assert_eq!(groups[0].permissions.len(), 2, "commandes kept too");
}

#[tokio::test]
async fn an_admin_caps_his_group_to_his_grid() {
    let conn = setup((1, 0, 1), true).await;
    db::exec(
        &conn,
        &format!(
            "INSERT INTO eihwaz_rights (user_id, resource_key, can_read, can_update_own) \
             VALUES ({}, 'articles', 1, 1)",
            pk_sql_literal(2)
        ),
    )
    .await;
    let groups = groups(&conn).await;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].permissions.len(), 1, "commandes: not in his grid");
    let articles = &groups[0].permissions[0];
    assert!(articles.crud.can_read && articles.crud.can_read_own && articles.crud.can_update_own);
    assert!(
        !articles.crud.can_update,
        "never turned into more than he has"
    );
    assert!(
        !articles.crud.can_create && !articles.crud.can_delete && !articles.crud.can_delete_own
    );
}

#[tokio::test]
async fn an_inactive_manager_gives_nothing() {
    let conn = setup((0, 1, 0), true).await;
    assert!(groups(&conn).await.is_empty());
}

#[tokio::test]
async fn a_member_manager_gives_nothing() {
    let conn = setup((1, 0, 0), true).await;
    assert!(groups(&conn).await.is_empty());
}

#[tokio::test]
async fn a_deactivated_group_gives_nothing() {
    let conn = setup((1, 1, 0), false).await;
    assert!(groups(&conn).await.is_empty());
}
