use super::*;
use crate::{
    auth::{permissions::Groupe, user::current_user::CurrentUser},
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

/// One group per entry of `groupes`.
fn user(rang: Rang, groupes: Vec<Vec<Permission>>, droits: Vec<Permission>) -> CurrentUser {
    CurrentUser {
        id: Pk::default(),
        username: "u".into(),
        rang,
        groupes: groupes
            .into_iter()
            .enumerate()
            .map(|(i, permissions)| Groupe {
                id: i as i32,
                nom: format!("g{i}"),
                is_staff: false,
                permissions,
            })
            .collect(),
        droits,
    }
}

#[test]
fn a_superuser_has_every_right_and_bypasses_a_lambda_without_group_none() {
    for key in ["plats", "users"] {
        let su = CrudAction::resolve(&user(Rang::Superuser, vec![], vec![]), key);
        let nobody = CrudAction::resolve(&user(Rang::Lambda, vec![], vec![]), key);
        for right in ALL {
            assert!(su.has(right), "{right:?}");
            assert!(!nobody.has(right), "{right:?}");
        }
        assert!(su.is_superuser);
        assert!(!nobody.is_superuser);
    }
}

#[test]
fn a_dirigeant_has_every_right_without_bypassing() {
    for key in ["plats", "users"] {
        let d = CrudAction::resolve(&user(Rang::Dirigeant, vec![], vec![]), key);
        for right in ALL {
            assert!(d.has(right), "{right:?}");
        }
        assert!(!d.is_superuser);
    }
}

#[test]
fn an_admin_has_only_what_his_account_holds() {
    let admin = user(
        Rang::Admin,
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
        "a framework table, when the dirigeant set it"
    );
    assert!(!users.has(Crud::Read));
    assert_eq!(
        CrudAction::resolve(&admin, "groupes"),
        CrudAction::default(),
        "nothing on a framework table not set"
    );
}

#[test]
fn an_admin_ignores_his_groups_and_a_lambda_his_account_rows() {
    let admin = user(
        Rang::Admin,
        vec![vec![perm("plats", |p| p.can_delete = true)]],
        vec![],
    );
    assert_eq!(CrudAction::resolve(&admin, "plats"), CrudAction::default());

    let demoted = user(
        Rang::Lambda,
        vec![],
        vec![perm("plats", |p| p.can_read = true)],
    );
    assert_eq!(
        CrudAction::resolve(&demoted, "plats"),
        CrudAction::default()
    );
}

#[test]
fn a_lambda_has_the_union_of_his_groups_never_on_a_framework_table() {
    let lambda = user(
        Rang::Lambda,
        vec![
            vec![
                perm("plats", |p| p.can_read = true),
                perm("users", |p| p.can_read = true),
            ],
            vec![perm("plats", |p| p.can_update = true)],
        ],
        vec![],
    );
    let plats = CrudAction::resolve(&lambda, "plats");
    assert!(plats.has(Crud::Read) && plats.has(Crud::Update));
    assert!(!plats.has(Crud::Create) && !plats.has(Crud::Delete));
    assert_eq!(CrudAction::resolve(&lambda, "users"), CrudAction::default());
}

#[test]
fn read_own_comes_from_the_rows() {
    let lambda = user(
        Rang::Lambda,
        vec![vec![perm("plats", |p| p.can_read_own = true)]],
        vec![],
    );
    let plats = CrudAction::resolve(&lambda, "plats");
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
        colonne: name.into(),
        can_read: read,
        can_create: false,
        can_update: false,
    };
    let plats = |cols: Vec<ColumnRight>| {
        perm("plats", |p| {
            p.can_read = true;
            p.colonnes = cols;
        })
    };

    let users = perm("users", |p| {
        p.can_read = true;
        p.colonnes = vec![col("email", true)];
    });
    let lambda = user(
        Rang::Lambda,
        vec![
            vec![plats(vec![col("titre", true)]), users],
            vec![plats(vec![col("prix", true), col("stock", false)])],
        ],
        vec![],
    );
    let cols = ReadableColumns::resolve(&lambda, "plats");
    assert!(
        cols.allows("titre") && cols.allows("prix"),
        "the union of the groups"
    );
    assert!(!cols.allows("stock") && !cols.allows("note"));
    assert_eq!(
        ReadableColumns::resolve(&lambda, "users"),
        ReadableColumns::Only(vec![]),
        "a group never opens a framework table"
    );

    let admin = user(Rang::Admin, vec![], vec![plats(vec![col("titre", true)])]);
    let cols = ReadableColumns::resolve(&admin, "plats");
    assert!(cols.allows("titre") && !cols.allows("prix"));

    let dirigeant = user(Rang::Dirigeant, vec![], vec![]);
    assert_eq!(
        ReadableColumns::resolve(&dirigeant, "users"),
        ReadableColumns::All
    );
}

/// Every framework table, not only the accounts: a group gets nothing on
/// any of them, its rows notwithstanding.
#[test]
fn a_group_opens_no_framework_table() {
    for key in FRAMEWORK_KEYS {
        let lambda = user(
            Rang::Lambda,
            vec![vec![perm(key, |p| {
                p.can_read = true;
                p.can_update = true;
            })]],
            vec![],
        );
        assert_eq!(lambda.rights_on(key), Rights::granted(None), "{key}");
    }
    let lambda = user(
        Rang::Lambda,
        vec![vec![perm("plats", |p| p.can_read = true)]],
        vec![],
    );
    assert!(lambda.rights_on("plats").crud.has(Crud::Read));
}

#[test]
fn column_writes_follow_their_own_ticks() {
    use crate::auth::permissions::ColumnRight;
    let admin = user(
        Rang::Admin,
        vec![],
        vec![perm("plats", |p| {
            p.can_update = true;
            p.colonnes = vec![
                ColumnRight {
                    colonne: "titre".into(),
                    can_read: true,
                    can_create: false,
                    can_update: true,
                },
                ColumnRight {
                    colonne: "prix".into(),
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

    let dirigeant = user(Rang::Dirigeant, vec![], vec![]);
    let cols = dirigeant.rights_on("plats").columns;
    assert!(cols.can_create("stock") && cols.can_update("stock"));
}
