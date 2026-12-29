use super::*;
use std::sync::Arc;

fn rights_row(key: &str, column: &str, ticked: &[&str]) -> group_rights::Model {
    let on = |right: &str| ticked.contains(&right);
    group_rights::Model {
        id: 1,
        groupe_id: None,
        user_id: None,
        resource_key: key.into(),
        colonne: column.into(),
        can_create: on("create"),
        can_read: on("read"),
        can_read_own: on("read_own"),
        can_update: on("update"),
        can_update_own: on("update_own"),
        can_delete: on("delete"),
        can_delete_own: on("delete_own"),
    }
}

/// Each right reads its own flag, and only it.
#[test]
fn each_table_right_reads_its_own_flag_only() {
    for right in Crud::ALL {
        let only = rights_row("notes", "", &[right.name()]);
        let none = rights_row("notes", "", &[]);
        assert!(only.has(right), "{right:?}: ticked");
        assert!(!none.has(right), "{right:?}: not ticked");
        for other in Crud::ALL.into_iter().filter(|o| *o != right) {
            assert!(!only.has(other), "{right:?} ticked leaks into {other:?}");
        }
    }
}

fn grid_table(key: &'static str, columns: &[&'static str]) -> GridTable {
    let boxed = |name: String| GridBox {
        name,
        ticked: false,
    };
    GridTable {
        key,
        title: key.to_string(),
        table: Crud::ALL
            .map(Crud::name)
            .iter()
            .map(|right| (right.to_string(), boxed(table_box(key, right))))
            .collect(),
        columns: columns
            .iter()
            .map(|&column| GridColumn {
                column,
                read: Some(boxed(column_box(key, column, "read"))),
                create: Some(boxed(column_box(key, column, "create"))),
                update: Some(boxed(column_box(key, column, "update"))),
            })
            .collect(),
    }
}

fn holder(key: &str, rights: &[&str], columns: &[(&str, bool, bool, bool)]) -> Permission {
    let on = |right: &str| rights.contains(&right);
    Permission {
        resource_key: key.into(),
        can_create: on("create"),
        can_read: on("read"),
        can_read_own: on("read_own"),
        can_update: on("update"),
        can_delete: on("delete"),
        can_update_own: on("update_own"),
        can_delete_own: on("delete_own"),
        colonnes: columns
            .iter()
            .map(
                |(name, read, create, update)| crate::auth::permissions::ColumnRight {
                    colonne: name.to_string(),
                    can_read: *read,
                    can_create: *create,
                    can_update: *update,
                },
            )
            .collect(),
    }
}

fn kept_rights(tables: &[GridTable], key: &str) -> Option<Vec<String>> {
    tables
        .iter()
        .find(|t| t.key == key)
        .map(|t| t.table.iter().map(|(label, _)| label.clone()).collect())
}

/// Each right a holder has is offered, nothing else; a full right covers its `_own`.
#[test]
fn an_admin_is_offered_the_rights_he_holds_a_full_right_covering_its_own() {
    for (held, offered) in [
        ("create", vec!["create"]),
        ("read", vec!["read_own", "read"]),
        ("read_own", vec!["read_own"]),
        ("update", vec!["update", "update_own"]),
        ("update_own", vec!["update_own"]),
        ("delete", vec!["delete", "delete_own"]),
        ("delete_own", vec!["delete_own"]),
    ] {
        let tables = within_holder(
            vec![grid_table("notes", &[])],
            &[holder("notes", &[held], &[])],
        );
        let mut got = kept_rights(&tables, "notes").unwrap_or_default();
        let mut want: Vec<String> = offered.iter().map(|s| s.to_string()).collect();
        got.sort();
        want.sort();
        assert_eq!(got, want, "holding {held}");
    }
}

#[test]
fn a_table_the_holder_has_no_right_on_is_left_out_by_name() {
    let tables = within_holder(
        vec![grid_table("notes", &[]), grid_table("other", &[])],
        &[holder("notes", &["read"], &[])],
    );
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].key, "notes");
    assert!(kept_rights(&tables, "other").is_none());

    // A holder's row with no right at all keeps nothing either.
    let tables = within_holder(vec![grid_table("notes", &[])], &[holder("notes", &[], &[])]);
    assert!(tables.is_empty(), "neither table right nor column");
}

#[test]
fn a_column_is_kept_by_name_with_the_rights_the_holder_has_on_it() {
    let tables = within_holder(
        vec![grid_table("notes", &["a", "b"])],
        &[holder("notes", &["read"], &[("a", true, false, true)])],
    );
    assert_eq!(tables.len(), 1);
    let columns = &tables[0].columns;
    assert_eq!(columns.len(), 1, "b: the holder has no right on it");
    assert_eq!(columns[0].column, "a");
    assert!(columns[0].read.is_some());
    assert!(columns[0].create.is_none(), "create not his");
    assert!(columns[0].update.is_some());

    let tables = within_holder(
        vec![grid_table("notes", &["a", "b"])],
        &[holder("notes", &["read"], &[("b", false, true, false)])],
    );
    let columns = &tables[0].columns;
    assert_eq!(columns.len(), 1);
    assert_eq!(columns[0].column, "b");
    assert!(columns[0].read.is_none());
    assert!(columns[0].create.is_some());
    assert!(columns[0].update.is_none());
}

/// A table stays while either its rights or its columns do.
#[test]
fn a_table_stays_while_either_its_rights_or_its_columns_stay() {
    let kept = |rights: &[&str], columns: &[(&str, bool, bool, bool)]| {
        !within_holder(
            vec![grid_table("notes", &["a"])],
            &[holder("notes", rights, columns)],
        )
        .is_empty()
    };
    assert!(kept(&["read"], &[]), "rights only");
    assert!(kept(&[], &[("a", true, false, false)]), "columns only");
    assert!(kept(&["read"], &[("a", true, false, false)]), "both");
    assert!(!kept(&[], &[]), "neither");
    // A holder's column the grid doesn't have keeps nothing.
    assert!(
        !kept(&[], &[("zzz", true, true, true)]),
        "no column in common"
    );
}

#[cfg(feature = "sqlite")]
mod with_a_site {
    use super::*;
    use crate::{
        admin::builder::{model_admin::ModelAdmin, site::AdminSite},
        auth::gate::test_support::fixtures::note::Entity,
    };

    fn ticked_names(table: &GridTable) -> Vec<&str> {
        table
            .table
            .iter()
            .filter(|(_, b)| b.ticked)
            .map(|(_, b)| b.name.as_str())
            .collect()
    }

    /// A row is the one of its own table and column: another table's row, or
    /// another column's, ticks nothing here.
    #[test]
    fn the_grid_is_ticked_from_the_rows_of_its_own_table_and_column() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let rows = [
            rights_row("users", "", &["read", "delete"]),
            rights_row("notes", "", &["create", "update_own"]),
            rights_row("users", "owner_id", &["read", "create", "update"]),
            rights_row("notes", "owner_id", &["read", "update"]),
        ];
        let tables = grid(&site, &rows, false);
        let notes = tables.iter().find(|t| t.key == "notes").expect("notes");
        assert_eq!(
            ticked_names(notes),
            ["t__notes__create", "t__notes__update_own"]
        );
        assert_eq!(notes.columns.len(), 1);
        let column = &notes.columns[0];
        assert_eq!(column.column, "owner_id");
        assert!(column.read.as_ref().unwrap().ticked);
        assert!(!column.create.as_ref().unwrap().ticked);
        assert!(column.update.as_ref().unwrap().ticked);

        let users = tables.iter().find(|t| t.key == "users").expect("users");
        assert_eq!(ticked_names(users), ["t__users__read", "t__users__delete"]);

        let empty = grid(&site, &[], false);
        let notes = empty.iter().find(|t| t.key == "notes").unwrap();
        assert!(ticked_names(notes).is_empty());
    }

    #[test]
    fn a_group_is_offered_the_developers_tables_and_an_admin_the_groups_floor_too() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let for_group: Vec<_> = grid(&site, &[], true).iter().map(|t| t.key).collect();
        assert_eq!(for_group, ["notes"]);

        let for_admin = grid(&site, &[], false);
        let keys: Vec<_> = for_admin.iter().map(|t| t.key).collect();
        assert_eq!(keys, ["users", "groupes", "notes"]);
        let groupes = kept_rights(&for_admin, "groupes").unwrap();
        assert_eq!(groupes.len(), 4, "the floor alone: {groupes:?}");
        let notes = kept_rights(&for_admin, "notes").unwrap();
        assert_eq!(notes.len(), 7);
    }

    async fn request_sending(boxes: &[&str]) -> Request {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        let engine = Arc::new(crate::engine::RuniqueEngine::new(
            crate::config::RuniqueConfig::default(),
            tera::Tera::default(),
            conn,
        ));
        let mut req = Request::new(
            engine,
            tower_sessions::Session::new(
                None,
                Arc::new(tower_sessions::MemoryStore::default()),
                None,
            ),
            crate::security::csrf::CsrfToken("ab".repeat(32)),
            axum::http::Method::POST,
        );
        req.prisme.data = boxes
            .iter()
            .map(|name| (name.to_string(), "1".to_string()))
            .collect();
        req
    }

    /// On an admin's grid the groups offer their floor alone: a full right
    /// on them, sent anyway, refuses the whole save before the gate.
    #[tokio::test]
    async fn a_full_right_on_the_groups_is_refused_on_an_admins_grid() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        for right in ["read", "update", "delete"] {
            let name = table_box(GROUPES, right);
            let req = request_sending(&["t__notes__read", name.as_str()]).await;
            assert!(sent_grid(&site, &req, false).is_none(), "{right}");
        }
        for right in ["create", "read_own", "update_own", "delete_own"] {
            let name = table_box(GROUPES, right);
            let req = request_sending(&[name.as_str()]).await;
            let grants = sent_grid(&site, &req, false).unwrap_or_else(|| panic!("{right}"));
            let groupes = grants.iter().find(|g| g.resource_key == GROUPES).unwrap();
            let t = groupes.table;
            let ticked = [t.create, t.read_own, t.update_own, t.delete_own];
            assert_eq!(ticked.iter().filter(|on| **on).count(), 1, "{right}");
            assert!(!t.read && !t.update && !t.delete, "{right}");
        }
    }

    /// The floor bears on the groups' table boxes: another table's full
    /// rights stay accepted.
    #[tokio::test]
    async fn the_groups_floor_leaves_the_other_tables_alone() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let req = request_sending(&["t__notes__read", "t__users__delete"]).await;
        let grants = sent_grid(&site, &req, false).expect("accepted");
        let notes = grants.iter().find(|g| g.resource_key == "notes").unwrap();
        assert!(notes.table.read);
        let users = grants.iter().find(|g| g.resource_key == "users").unwrap();
        assert!(users.table.delete);
    }

    /// A group's grid has no groups table: the box is unknown there.
    #[tokio::test]
    async fn a_groups_box_is_unknown_on_a_groups_grid() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let name = table_box(GROUPES, "create");
        let req = request_sending(&[name.as_str()]).await;
        assert!(sent_grid(&site, &req, true).is_none());
        let req = request_sending(&["t__notes__read"]).await;
        assert!(sent_grid(&site, &req, true).is_some());
    }
}
