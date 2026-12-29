use super::*;
use crate::{
    auth::{permissions::Group, user::current_user::CurrentUser},
    schema::pk_type::Pk,
};

const ALL: [Crud; 7] = [
    Crud::Create,
    Crud::Read,
    Crud::ReadOwn,
    Crud::Update,
    Crud::UpdateOwn,
    Crud::Delete,
    Crud::DeleteOwn,
];

fn perm(key: &str, set: impl FnOnce(&mut Permission)) -> Permission {
    let mut p = Permission::zeroed(key.into());
    set(&mut p);
    p
}

/// One group per entry of `groups`.
fn user(rank: Rank, groups: Vec<Vec<Permission>>, rights: Vec<Permission>) -> CurrentUser {
    CurrentUser {
        id: Pk::default(),
        username: "u".into(),
        rank,
        groups: groups
            .into_iter()
            .enumerate()
            .map(|(i, permissions)| Group {
                id: i as i32,
                name: format!("g{i}"),
                is_staff: false,
                permissions,
            })
            .collect(),
        rights,
    }
}

#[test]
fn a_superuser_has_every_right_and_bypasses_a_member_without_group_none() {
    for key in ["plats", "users"] {
        let su = CrudAction::resolve(&user(Rank::Superuser, vec![], vec![]), key);
        let nobody = CrudAction::resolve(&user(Rank::Member, vec![], vec![]), key);
        for right in ALL {
            assert!(su.has(right), "{right:?}");
            assert!(!nobody.has(right), "{right:?}");
        }
        assert!(su.is_superuser);
        assert!(!nobody.is_superuser);
    }
}

#[test]
fn a_director_has_every_right_without_bypassing() {
    for key in ["plats", "users"] {
        let d = CrudAction::resolve(&user(Rank::Director, vec![], vec![]), key);
        for right in ALL {
            assert!(d.has(right), "{right:?}");
        }
        assert!(!d.is_superuser);
    }
}

#[test]
fn an_admin_has_only_what_his_account_holds() {
    let admin = user(
        Rank::Admin,
        vec![],
        vec![
            perm("plats", |p| p.can_read = true),
            perm("users", |p| p.can_update = true),
        ],
    );
    let plats = CrudAction::resolve(&admin, "plats");
    assert!(plats.has(Crud::Read));
    assert!(!plats.has(Crud::Create) && !plats.has(Crud::Update) && !plats.has(Crud::Delete));
    assert_eq!(CrudAction::resolve(&admin, "menus"), CrudAction::default());

    let users = CrudAction::resolve(&admin, "users");
    assert!(
        users.has(Crud::Update),
        "a framework table, when the director set it"
    );
    assert!(!users.has(Crud::Read));
    assert_eq!(
        CrudAction::resolve(&admin, "groups"),
        CrudAction::default(),
        "nothing on a framework table not set"
    );
}

#[test]
fn an_admin_ignores_his_groups_and_a_member_his_account_rows() {
    let admin = user(
        Rank::Admin,
        vec![vec![perm("plats", |p| p.can_delete = true)]],
        vec![],
    );
    assert_eq!(CrudAction::resolve(&admin, "plats"), CrudAction::default());

    let demoted = user(
        Rank::Member,
        vec![],
        vec![perm("plats", |p| p.can_read = true)],
    );
    assert_eq!(
        CrudAction::resolve(&demoted, "plats"),
        CrudAction::default()
    );
}

#[test]
fn a_member_has_the_union_of_his_groups_never_on_a_framework_table() {
    let member = user(
        Rank::Member,
        vec![
            vec![
                perm("plats", |p| p.can_read = true),
                perm("users", |p| p.can_read = true),
            ],
            vec![perm("plats", |p| p.can_update = true)],
        ],
        vec![],
    );
    let plats = CrudAction::resolve(&member, "plats");
    assert!(plats.has(Crud::Read) && plats.has(Crud::Update));
    assert!(!plats.has(Crud::Create) && !plats.has(Crud::Delete));
    assert_eq!(CrudAction::resolve(&member, "users"), CrudAction::default());
}

#[test]
fn read_own_comes_from_the_rows() {
    let member = user(
        Rank::Member,
        vec![vec![perm("plats", |p| p.can_read_own = true)]],
        vec![],
    );
    let plats = CrudAction::resolve(&member, "plats");
    assert!(plats.has(Crud::ReadOwn));
    assert!(!plats.has(Crud::Read));
}

#[test]
fn has_reads_the_matching_flag_only() {
    let only_update_own = CrudAction {
        can_update_own: true,
        ..Default::default()
    };
    assert!(only_update_own.has(Crud::UpdateOwn));
    assert!(!only_update_own.has(Crud::Update));
    assert!(!only_update_own.has(Crud::DeleteOwn));
    assert!(!only_update_own.has(Crud::ReadOwn));
}
#[test]
fn readable_columns_follow_the_rank_and_the_ticked_columns() {
    use crate::auth::permissions::ColumnRight;
    let col = |name: &str, read: bool| ColumnRight {
        column_name: name.into(),
        can_read: read,
        can_create: false,
        can_update: false,
    };
    let plats = |cols: Vec<ColumnRight>| {
        perm("plats", |p| {
            p.can_read = true;
            p.columns = cols;
        })
    };

    let users = perm("users", |p| {
        p.can_read = true;
        p.columns = vec![col("email", true)];
    });
    let member = user(
        Rank::Member,
        vec![
            vec![plats(vec![col("titre", true)]), users],
            vec![plats(vec![col("prix", true), col("stock", false)])],
        ],
        vec![],
    );
    let cols = ReadableColumns::resolve(&member, "plats");
    assert!(
        cols.allows("titre") && cols.allows("prix"),
        "the union of the groups"
    );
    assert!(!cols.allows("stock") && !cols.allows("note"));
    assert_eq!(
        ReadableColumns::resolve(&member, "users"),
        ReadableColumns::Only(vec![]),
        "a group never opens a framework table"
    );

    let admin = user(Rank::Admin, vec![], vec![plats(vec![col("titre", true)])]);
    let cols = ReadableColumns::resolve(&admin, "plats");
    assert!(cols.allows("titre") && !cols.allows("prix"));

    let director = user(Rank::Director, vec![], vec![]);
    assert_eq!(
        ReadableColumns::resolve(&director, "users"),
        ReadableColumns::All
    );
}

/// Every framework table, not only the accounts: a group gets nothing on
/// any of them, its rows notwithstanding.
#[test]
fn a_group_opens_no_framework_table() {
    for key in FRAMEWORK_KEYS {
        let member = user(
            Rank::Member,
            vec![vec![perm(key, |p| {
                p.can_read = true;
                p.can_update = true;
            })]],
            vec![],
        );
        assert_eq!(member.rights_on(key), Rights::granted(None), "{key}");
    }
    let member = user(
        Rank::Member,
        vec![vec![perm("plats", |p| p.can_read = true)]],
        vec![],
    );
    assert!(member.rights_on("plats").crud.has(Crud::Read));
}

#[test]
fn column_writes_follow_their_own_ticks() {
    use crate::auth::permissions::ColumnRight;
    let admin = user(
        Rank::Admin,
        vec![],
        vec![perm("plats", |p| {
            p.can_update = true;
            p.columns = vec![
                ColumnRight {
                    column_name: "titre".into(),
                    can_read: true,
                    can_create: false,
                    can_update: true,
                },
                ColumnRight {
                    column_name: "prix".into(),
                    can_read: true,
                    can_create: true,
                    can_update: false,
                },
            ];
        })],
    );
    let cols = admin.rights_on("plats").columns;
    assert!(cols.can_update("titre") && !cols.can_create("titre"));
    assert!(cols.can_create("prix") && !cols.can_update("prix"));
    assert!(!cols.can_create("stock") && !cols.can_update("stock"));

    let director = user(Rank::Director, vec![], vec![]);
    let cols = director.rights_on("plats").columns;
    assert!(cols.can_create("stock") && cols.can_update("stock"));
}
