//! Tests : CurrentUser
//! Couvre : rights_on (union des groupes), can_access_resource, can_access_admin

use runique::auth::{
    permissions::{Group, Permission, rank::Rank},
    user::current_user::CurrentUser,
};

use crate::helpers::pk::pk;

fn perm(resource: &str, create: bool, read: bool, update: bool, delete: bool) -> Permission {
    Permission {
        resource_key: resource.to_string(),
        crud: runique::auth::permissions::rights::CrudAction {
            can_create: create,
            can_read: read,
            can_read_own: false,
            can_update: update,
            can_delete: delete,
            can_update_own: false,
            can_delete_own: false,
        },
        columns: Vec::new(),
    }
}

/// `is_staff`: whether the account's only group opens the admin.
fn user(is_staff: bool, rank: Rank, permissions_v: Vec<Permission>) -> CurrentUser {
    CurrentUser {
        id: pk(1),
        username: "alice".to_string(),
        rank,
        groups: vec![Group {
            id: 1,
            name: "test_group".into(),
            is_staff,
            permissions: permissions_v,
        }],
        rights: Vec::new(),
    }
}

#[test]
fn test_can_access_resource_matching() {
    let u = user(
        false,
        Rank::Member,
        vec![perm("articles", false, true, false, false)],
    );
    assert!(u.can_access_resource("articles"));
}

#[test]
fn test_can_access_resource_no_read() {
    let u = user(
        false,
        Rank::Member,
        vec![perm("articles", true, false, false, false)],
    );
    assert!(!u.can_access_resource("articles")); // need can_read
}

#[test]
fn test_can_access_resource_missing() {
    let u = user(
        false,
        Rank::Member,
        vec![perm("users", false, true, false, false)],
    );
    assert!(!u.can_access_resource("articles"));
}

#[test]
fn test_superuser_can_access_anything() {
    let u = user(false, Rank::Superuser, vec![]);
    assert!(u.can_access_resource("articles"));
    assert!(u.can_access_resource("anything"));
}

#[test]
fn test_can_access_admin() {
    assert!(user(true, Rank::Member, vec![]).can_access_admin());
    assert!(!user(false, Rank::Member, vec![]).can_access_admin());
    for rank in [Rank::Admin, Rank::Director, Rank::Superuser] {
        assert!(user(false, rank, vec![]).can_access_admin(), "{rank:?}");
    }
}

#[test]
fn test_is_staff_needs_one_staff_group() {
    let mut u = user(false, Rank::Member, vec![]);
    assert!(!u.is_staff());
    u.groups.push(Group {
        id: 2,
        name: "equipe".into(),
        is_staff: true,
        permissions: vec![],
    });
    assert!(u.is_staff());
    u.groups.clear();
    assert!(!u.is_staff(), "no group, no staff");
}

/// The rank decides: the director reads everything like the superuser; an
/// admin without his own grid and a member without a group read nothing.
#[test]
fn test_the_rank_decides_who_reads_without_rights() {
    for rank in [Rank::Superuser, Rank::Director] {
        assert!(
            user(false, rank, vec![]).can_access_resource("articles"),
            "{rank:?}"
        );
    }
    for rank in [Rank::Member, Rank::Admin] {
        assert!(
            !user(true, rank, vec![]).can_access_resource("articles"),
            "{rank:?}"
        );
    }
}

/// An admin reads by his own grid, never by his groups.
#[test]
fn test_an_admin_reads_by_his_grid_not_his_groups() {
    let mut admin = user(
        false,
        Rank::Admin,
        vec![perm("articles", false, true, false, false)],
    );
    assert!(!admin.can_access_resource("articles"), "group ignored");
    admin.rights = vec![perm("articles", false, true, false, false)];
    assert!(admin.can_access_resource("articles"), "his grid");
}

#[test]
fn test_rights_on_merges_the_groups() {
    let u = CurrentUser {
        id: pk(1),
        username: "".into(),
        rank: runique::auth::permissions::rank::Rank::Member,
        groups: vec![
            Group {
                id: 1,
                name: "g1".into(),
                is_staff: true,
                permissions: vec![perm("articles", true, false, false, false)],
            },
            Group {
                id: 2,
                name: "g2".into(),
                is_staff: true,
                permissions: vec![perm("articles", false, true, false, false)],
            },
        ],
        rights: Vec::new(),
    };

    let p = u.rights_on("articles").crud;
    assert!(p.can_create);
    assert!(p.can_read);
    assert!(!p.can_update);
}
