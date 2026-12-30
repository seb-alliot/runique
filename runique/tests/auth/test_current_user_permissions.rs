//! Tests: rights of a `CurrentUser` aggregated across groups.

use runique::auth::permissions::{Group, Permission};

use crate::helpers::pk::pk;

fn make_group(resource: &str, can_read: bool) -> Group {
    Group {
        id: 1,
        name: "test".to_string(),
        is_staff: true,
        permissions: vec![Permission {
            resource_key: resource.to_string(),
            crud: runique::auth::permissions::rights::CrudAction {
                can_create: false,
                can_read,
                can_read_own: false,
                can_update: false,
                can_delete: false,
                can_update_own: false,
                can_delete_own: false,
            },
            columns: Vec::new(),
        }],
    }
}

// ═══════════════════════════════════════════════════════════════
// Agrégation multi-groupes (via CurrentUser)
// ═══════════════════════════════════════════════════════════════

#[test]
fn test_multi_groups_or_permissions() {
    use runique::auth::{permissions::Group, user::current_user::CurrentUser};

    let user = CurrentUser {
        id: pk(10_008),
        username: "alice".into(),
        rank: runique::auth::permissions::rank::Rank::Member,
        groups: vec![
            Group {
                id: 1,
                name: "moderateur".into(),
                is_staff: true,
                permissions: vec![Permission {
                    resource_key: "articles".to_string(),
                    crud: runique::auth::permissions::rights::CrudAction {
                        can_create: false,
                        can_read: true,
                        can_read_own: false,
                        can_update: false,
                        can_delete: false,
                        can_update_own: false,
                        can_delete_own: false,
                    },
                    columns: Vec::new(),
                }],
            },
            Group {
                id: 2,
                name: "editeur".into(),
                is_staff: true,
                permissions: vec![Permission {
                    resource_key: "articles".to_string(),
                    crud: runique::auth::permissions::rights::CrudAction {
                        can_create: true,
                        can_read: false,
                        can_read_own: false,
                        can_update: true,
                        can_delete: false,
                        can_update_own: false,
                        can_delete_own: false,
                    },
                    columns: Vec::new(),
                }],
            },
        ],
        rights: Vec::new(),
    };

    let p = user.rights_on("articles").crud;
    // OR des deux groupes
    assert!(p.can_create);
    assert!(p.can_read);
    assert!(p.can_update);
    assert!(!p.can_delete);
}

#[test]
fn test_can_access_resource_necessite_can_read() {
    use runique::auth::user::current_user::CurrentUser;

    let user = CurrentUser {
        id: pk(10_009),
        username: "bob".into(),
        rank: runique::auth::permissions::rank::Rank::Member,
        groups: vec![make_group("articles", false)], // can_read = false
        rights: Vec::new(),
    };
    assert!(!user.can_access_resource("articles"));
}

#[test]
fn test_can_access_resource_avec_can_read() {
    use runique::auth::user::current_user::CurrentUser;

    let user = CurrentUser {
        id: pk(10_010),
        username: "carol".into(),
        rank: runique::auth::permissions::rank::Rank::Member,
        groups: vec![make_group("articles", true)], // can_read = true
        rights: Vec::new(),
    };
    assert!(user.can_access_resource("articles"));
}
