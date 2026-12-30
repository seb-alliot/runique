use super::*;
use std::sync::Arc;

fn rights(ticked: &[&str]) -> CrudAction {
    CrudAction::from_fn(|right| ticked.contains(&right.name()))
}

/// Each right reads its own flag, and only it.
#[test]
fn each_table_right_reads_its_own_flag_only() {
    let none = rights(&[]);
    for right in Crud::ALL {
        let only = rights(&[right.name()]);
        assert!(only.has(right), "{right:?}: ticked");
        assert!(!none.has(right), "{right:?}: not ticked");
        for other in Crud::ALL.into_iter().filter(|o| *o != right) {
            assert!(!only.has(other), "{right:?} ticked leaks into {other:?}");
        }
    }
}

fn holder(key: &str, ticked: &[&str], columns: &[(&str, bool, bool, bool)]) -> Permission {
    Permission {
        resource_key: key.into(),
        crud: rights(ticked),
        columns: columns
            .iter()
            .map(|(name, read, create, update)| ColumnRight {
                column_name: name.to_string(),
                can_read: *read,
                can_create: *create,
                can_update: *update,
            })
            .collect(),
    }
}

fn kept_rights(tables: &[GridTable], key: &str) -> Option<Vec<String>> {
    tables
        .iter()
        .find(|t| t.key == key)
        .map(|t| t.table.iter().map(|(label, _)| label.clone()).collect())
}

/// Each right a giver has is offered, nothing else; a full right covers its `_own`.
#[test]
fn an_admin_is_offered_the_rights_he_holds_a_full_right_covering_its_own() {
    for (held, offered) in [
        ("create", vec!["create"]),
        ("read", vec!["read", "read_own"]),
        ("read_own", vec!["read_own"]),
        ("update", vec!["update", "update_own"]),
        ("update_own", vec!["update_own"]),
        ("delete", vec!["delete", "delete_own"]),
        ("delete_own", vec!["delete_own"]),
    ] {
        let giver = [holder("notes", &[held], &[])];
        let offer = GridScope::Group {
            giver: Some(&giver),
        }
        .offer("notes")
        .expect("notes");
        let mut got: Vec<&str> = Crud::ALL
            .into_iter()
            .filter(|right| offer.table(*right))
            .map(Crud::name)
            .collect();
        got.sort_unstable();
        assert_eq!(got, offered, "holding {held}");
    }
}

#[test]
fn a_column_offers_the_rights_the_giver_has_on_it_alone() {
    let giver = holder(
        "notes",
        &["read"],
        &[("a", true, false, true), ("b", false, true, false)],
    );
    let offered = |offer: Offer, column: &str| ColumnRight::RIGHTS.map(offer.column(column));
    let held = Offer::Held(&giver);
    assert_eq!(offered(held, "a"), [true, false, true]);
    assert_eq!(offered(held, "b"), [false, true, false]);
    assert_eq!(offered(held, "c"), [false; 3], "no right on it");
    assert_eq!(offered(Offer::All, "c"), [true; 3]);
    assert_eq!(offered(Offer::GroupFloor, "c"), [true; 3], "tables only");
}

/// The framework's tables are never a group's, whoever sets it.
#[test]
fn a_groups_grid_never_offers_a_framework_table() {
    for key in FRAMEWORK_KEYS {
        let giver = [holder(key, &["read", "update"], &[])];
        for giver in [None, Some(&giver[..])] {
            assert!(GridScope::Group { giver }.offer(key).is_none(), "{key}");
        }
        assert!(GridScope::Admin.offer(key).is_some(), "{key}");
    }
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
        let held = [
            holder(
                "users",
                &["read", "delete"],
                &[("owner_id", true, true, true)],
            ),
            holder(
                "notes",
                &["create", "update_own"],
                &[
                    ("owner_id", true, false, true),
                    ("body", false, true, false),
                ],
            ),
        ];
        let tables = grid(&site, &held, GridScope::Admin);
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

        let empty = grid(&site, &[], GridScope::Admin);
        let notes = empty.iter().find(|t| t.key == "notes").unwrap();
        assert!(ticked_names(notes).is_empty());
    }

    #[test]
    fn a_group_is_offered_the_developers_tables_and_an_admin_the_groups_floor_too() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let for_group: Vec<_> = grid(&site, &[], GridScope::Group { giver: None })
            .iter()
            .map(|t| t.key)
            .collect();
        assert_eq!(for_group, ["notes"]);

        let for_admin = grid(&site, &[], GridScope::Admin);
        let keys: Vec<_> = for_admin.iter().map(|t| t.key).collect();
        assert_eq!(keys, ["users", "groups", "notes"]);
        let groups = kept_rights(&for_admin, "groups").unwrap();
        assert_eq!(groups.len(), 4, "the floor alone: {groups:?}");
        let notes = kept_rights(&for_admin, "notes").unwrap();
        assert_eq!(notes.len(), 7);
    }

    /// The keys, rights and columns an admin with `giver` sees on a group's grid.
    fn shown(giver: &[Permission]) -> Vec<(&'static str, usize, Vec<&'static str>)> {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let scope = GridScope::Group { giver: Some(giver) };
        grid(&site, &[], scope)
            .into_iter()
            .map(|t| {
                let columns = t.columns.iter().map(|c| c.column).collect();
                (t.key, t.table.len(), columns)
            })
            .collect()
    }

    /// A table stays while either its rights or its columns do, and one the
    /// giver holds nothing on is left out, name included.
    #[test]
    fn a_table_shows_while_the_giver_holds_a_right_or_a_column_on_it() {
        let owner = ("owner_id", true, false, false);
        let on_notes = |ticked: &[&str], columns: &[(&str, bool, bool, bool)]| {
            shown(&[holder("notes", ticked, columns)])
        };
        assert_eq!(on_notes(&["create"], &[]), [("notes", 1, vec![])]);
        assert_eq!(on_notes(&[], &[owner]), [("notes", 0, vec!["owner_id"])]);
        assert_eq!(
            on_notes(&["read"], &[owner]),
            [("notes", 2, vec!["owner_id"])]
        );
        assert!(on_notes(&[], &[]).is_empty(), "neither");
        assert!(
            on_notes(&[], &[("zzz", true, true, true)]).is_empty(),
            "no column in common"
        );
        assert!(shown(&[holder("other", &["read"], &[])]).is_empty());
        assert!(shown(&[]).is_empty(), "no right at all");
    }

    /// What the page shows and what it reads back are the same boxes: one the
    /// giver doesn't hold refuses the whole save.
    #[tokio::test]
    async fn a_box_the_giver_does_not_hold_is_unknown() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let giver = [holder(
            "notes",
            &["read", "update_own"],
            &[("owner_id", true, false, false)],
        )];
        let scope = GridScope::Group {
            giver: Some(&giver),
        };
        for (name, accepted) in [
            ("t__notes__read", true),
            ("t__notes__read_own", true),
            ("t__notes__update_own", true),
            ("t__notes__update", false),
            ("t__notes__create", false),
            ("t__notes__delete_own", false),
            ("c__notes__owner_id__read", true),
            ("c__notes__owner_id__create", false),
            ("c__notes__owner_id__update", false),
            ("t__users__read", false),
        ] {
            let req = request_sending(&[name]).await;
            assert_eq!(sent_grid(&site, &req, scope).is_some(), accepted, "{name}");
            let on_page = grid(&site, &[], scope).iter().any(|t| {
                t.table.iter().any(|(_, b)| b.name == name)
                    || t.columns.iter().any(|c| {
                        [&c.read, &c.create, &c.update]
                            .into_iter()
                            .flatten()
                            .any(|b| b.name == name)
                    })
            });
            assert_eq!(on_page, accepted, "{name} on the page");
        }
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

    /// A box counts by its value: unticked when it says no, the whole form
    /// refused when it says neither.
    #[tokio::test]
    async fn a_box_is_ticked_by_its_value() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        for (value, ticked) in [
            ("1", Some(true)),
            ("on", Some(true)),
            ("true", Some(true)),
            ("0", Some(false)),
            ("off", Some(false)),
            ("false", Some(false)),
            ("", None),
            ("banana", None),
        ] {
            let mut req = request_sending(&["t__notes__read", "g__1", "g__2"]).await;
            for name in ["t__notes__read", "g__2"] {
                req.prisme.data.insert(name.into(), value.into());
            }
            let grid = sent_grid(&site, &req, GridScope::Admin);
            let read = grid.map(|grants| {
                let notes = grants.iter().find(|g| g.resource_key == "notes");
                notes.is_some_and(|g| g.crud.can_read)
            });
            assert_eq!(read, ticked, "{value:?}");

            let mut groups = crate::admin::ticked_boxes::<i32, Vec<i32>>(&req, "g__");
            if let Some(ids) = &mut groups {
                ids.sort_unstable();
            }
            let expected = ticked.map(|on| if on { vec![1, 2] } else { vec![1] });
            assert_eq!(groups, expected, "{value:?}");
        }
    }

    /// On an admin's grid the groups offer their floor alone: a full right
    /// on them, sent anyway, refuses the whole save before the gate.
    #[tokio::test]
    async fn a_full_right_on_the_groups_is_refused_on_an_admins_grid() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        for right in ["read", "update", "delete"] {
            let name = table_box(GROUPS, right);
            let req = request_sending(&["t__notes__read", name.as_str()]).await;
            assert!(
                sent_grid(&site, &req, GridScope::Admin).is_none(),
                "{right}"
            );
        }
        for right in ["create", "read_own", "update_own", "delete_own"] {
            let name = table_box(GROUPS, right);
            let req = request_sending(&[name.as_str()]).await;
            let grants =
                sent_grid(&site, &req, GridScope::Admin).unwrap_or_else(|| panic!("{right}"));
            let groups = grants.iter().find(|g| g.resource_key == GROUPS).unwrap();
            assert_eq!(groups.crud, rights(&[right]));
        }
    }

    /// The floor bears on the groups' table boxes: another table's full
    /// rights stay accepted.
    #[tokio::test]
    async fn the_groups_floor_leaves_the_other_tables_alone() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let req = request_sending(&["t__notes__read", "t__users__delete"]).await;
        let grants = sent_grid(&site, &req, GridScope::Admin).expect("accepted");
        let notes = grants.iter().find(|g| g.resource_key == "notes").unwrap();
        assert!(notes.crud.can_read);
        let users = grants.iter().find(|g| g.resource_key == "users").unwrap();
        assert!(users.crud.can_delete);
    }

    /// A group's grid has no groups table: the box is unknown there.
    #[tokio::test]
    async fn a_groups_box_is_unknown_on_a_groups_grid() {
        let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
        let name = table_box(GROUPS, "create");
        let req = request_sending(&[name.as_str()]).await;
        assert!(sent_grid(&site, &req, GridScope::Group { giver: None }).is_none());
        let req = request_sending(&["t__notes__read"]).await;
        assert!(sent_grid(&site, &req, GridScope::Group { giver: None }).is_some());
    }
}
