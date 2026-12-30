use super::AdminSite;
use crate::{
    admin::{
        builder::{list::ListQuery, model_admin::ModelAdmin},
        error::AdminError,
    },
    auth::{
        gate::test_support::fixtures::{
            db,
            note::{Column, Entity},
            pk, staff,
        },
        user,
    },
};

#[test]
fn distinct_valid_models_pass() {
    let site = AdminSite::default()
        .register(ModelAdmin::<Entity>::new().form(|f| f.fields([Column::OwnerId])))
        .accounts_users(ModelAdmin::<user::Entity>::new());
    assert!(site.check().is_empty(), "{:?}", site.check());
}

#[test]
fn the_accounts_are_served_without_any_declaration() {
    let site = AdminSite::default();
    assert!(site.check().is_empty(), "{:?}", site.check());
    assert!(site.model("users").is_some());
    assert_eq!(site.keys(), ["users", "groups"]);
    assert!(!site.has_project_models());
}

#[test]
fn the_default_accounts_declare_their_list_and_their_form() {
    let site = AdminSite::default();
    let summary = site.model("users").unwrap().boot_summary();
    // username, email, is_active; the form's two fields and the key.
    assert_eq!(
        (summary.display, summary.filters, summary.actions),
        (3, 0, 0)
    );
    assert_eq!(summary.form_fields, 3);
    assert!(summary.without_effect.is_empty());
}

#[test]
fn project_models_are_the_registered_ones_only() {
    let site = AdminSite::default();
    assert_eq!(site.project_models().count(), 0);
    let site = site.register(ModelAdmin::<Entity>::new());
    let keys: Vec<_> = site.project_models().map(|m| m.key()).collect();
    assert_eq!(keys, ["notes"]);
}

#[test]
fn a_registered_model_is_a_project_model() {
    let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
    assert!(site.has_project_models());
    assert_eq!(site.keys(), ["users", "groups", "notes"]);
}

/// The accounts are replaced on purpose, never by a key that happens to match.
#[test]
fn registering_the_accounts_key_is_refused() {
    let site = AdminSite::default().register(ModelAdmin::<user::Entity>::new());
    let errors = site.check();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("accounts_users()"), "{errors:?}");
}

#[test]
fn the_accounts_cant_be_replaced_by_another_table() {
    let site = AdminSite::default().accounts_users(ModelAdmin::<Entity>::new());
    let errors = site.check();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("must be the `eihwaz_users` table")),
        "{errors:?}"
    );
    assert!(
        site.model("users").is_none(),
        "the notes took the accounts' place"
    );
}

#[test]
fn a_model_registered_twice_is_refused() {
    let site = AdminSite::default()
        .register(ModelAdmin::<Entity>::new())
        .register(ModelAdmin::<Entity>::new());
    let errors = site.check();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("registered twice"), "{errors:?}");
}

#[test]
fn each_invalid_model_reports_its_own_error() {
    let site = AdminSite::default()
        .register(
            ModelAdmin::<Entity>::new().list(|l| l.display([Column::OwnerId]).links([Column::Id])),
        )
        .accounts_users(
            ModelAdmin::<user::Entity>::new().form(|f| f.fields([user::Column::IsSuperuser])),
        );
    let errors = site.check();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors.iter().any(|e| e.contains("admin `notes`")),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|e| e.contains("admin `users`")),
        "{errors:?}"
    );
}

fn with_rank(
    rank: crate::auth::permissions::rank::Rank,
) -> crate::auth::user::current_user::CurrentUser {
    let mut user = staff(pk(40), "nothing", [false; 7]);
    user.rank = rank;
    user
}
/// The rights come with the model's own framework flag: a group never
/// opens the accounts, whatever the caller, an admin only by his account.
#[test]
fn rights_carry_the_framework_flag_of_the_model() {
    use crate::auth::gate::decision::rights::{Crud, CrudAction};
    let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
    let mut user = staff(pk(10), "users", [true; 7]);
    let accounts = site.model("users").unwrap();
    assert_eq!(accounts.rights(&user), CrudAction::default());

    user.rank = crate::auth::permissions::rank::Rank::Admin;
    user.rights = user.groups[0].permissions.clone();
    assert!(accounts.rights(&user).has(Crud::Read));

    let notes = staff(
        pk(10),
        "notes",
        [false, true, false, false, false, false, false],
    );
    assert!(site.model("notes").unwrap().rights(&notes).has(Crud::Read));
}

fn nav_keys(
    site: &AdminSite,
    user: &crate::auth::user::current_user::CurrentUser,
    order: &[String],
) -> Vec<&'static str> {
    site.navigation(user, order)
        .into_iter()
        .map(|e| e.key)
        .collect()
}

/// The navigation lists a model as soon as one right opens it, one only:
/// creating, without reading, is enough to see it.
#[test]
fn the_navigation_lists_only_the_models_a_right_opens() {
    let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
    let creator = staff(
        pk(10),
        "notes",
        [true, false, false, false, false, false, false],
    );
    assert_eq!(
        nav_keys(&site, &creator, &[]),
        ["notes"],
        "a member never sees the accounts"
    );
    let nobody = staff(pk(10), "other", [true, true, false, true, true, true, true]);
    assert!(nav_keys(&site, &nobody, &[]).is_empty());
    let su = with_rank(crate::auth::permissions::rank::Rank::Superuser);
    assert_eq!(
        nav_keys(&site, &su, &[]),
        ["groups", "notes", "users"],
        "sorted by title"
    );
}

#[test]
fn a_declared_order_comes_before_the_titles() {
    let site = AdminSite::default().register(ModelAdmin::<Entity>::new());
    let su = with_rank(crate::auth::permissions::rank::Rank::Superuser);
    assert_eq!(
        nav_keys(&site, &su, &["users".to_string()]),
        ["users", "groups", "notes"]
    );
}

/// One query for every count, each under the gate: the accounts and the
/// notes for a superuser, the notes alone for a member who may read them,
/// nothing for one who may not.
#[tokio::test]
async fn the_counts_follow_the_gate() {
    use sea_orm::{ConnectionTrait, Schema};
    let db = db().await;
    // The groups the framework serves are counted with the rest.
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    db.execute(&schema.create_table_from_entity(crate::auth::permissions::group::Entity))
        .await
        .unwrap();
    let site = AdminSite::default().register(ModelAdmin::<Entity>::new());

    let su = with_rank(crate::auth::permissions::rank::Rank::Superuser);
    let counts = site.counts(&db, &su).await.unwrap();
    assert_eq!(counts.get("notes"), Some(&3));
    assert_eq!(counts.get("users"), Some(&4));

    let reader = staff(
        pk(10),
        "notes",
        [false, true, false, false, false, false, false],
    );
    let counts = site.counts(&db, &reader).await.unwrap();
    assert_eq!(counts.get("notes"), Some(&3));
    assert_eq!(
        counts.get("users"),
        None,
        "a member never counts the accounts"
    );

    let nobody = staff(pk(10), "other", [true, true, false, true, true, true, true]);
    assert!(site.counts(&db, &nobody).await.unwrap().is_empty());
}

#[test]
fn a_declared_title_names_the_model_in_the_navigation() {
    let site = AdminSite::default().register(ModelAdmin::<Entity>::new().title("Mes notes"));
    let su = with_rank(crate::auth::permissions::rank::Rank::Superuser);
    let titles: Vec<String> = site
        .navigation(&su, &[])
        .into_iter()
        .map(|e| e.title)
        .collect();
    assert_eq!(titles, ["Groups", "Mes notes", "Users"]);
}

#[test]
fn a_key_without_verbose_name_is_shown_readable() {
    use crate::admin::builder::registered::readable;
    assert_eq!(readable("doc_page"), "Doc page");
    assert_eq!(readable("users"), "Users");
    assert_eq!(readable("test_all_fields"), "Test all fields");
    assert_eq!(readable("état_civil"), "État civil");
    assert_eq!(readable(""), "");
}

/// No `display` declared: every column but the secret ones, and on the
/// accounts only their name, email and state, never the activation date.
#[test]
fn an_undeclared_display_shows_the_safe_columns() {
    let notes = ModelAdmin::<Entity>::new().with_default_display();
    assert_eq!(notes.list.lists_using("owner_id"), ["display"]);
    assert_eq!(notes.list.lists_using("id"), ["display"]);

    let accounts = ModelAdmin::<user::Entity>::new().with_default_display();
    for shown in ["username", "email", "is_active"] {
        assert_eq!(accounts.list.lists_using(shown), ["display"], "{shown}");
    }
    for hidden in [
        "password",
        "activated_at",
        "session_version",
        "is_superuser",
        "is_director",
        "is_admin",
    ] {
        assert!(accounts.list.lists_using(hidden).is_empty(), "{hidden}");
    }
}

#[test]
fn a_declared_display_is_kept() {
    let notes = ModelAdmin::<Entity>::new()
        .list(|l| l.display([Column::OwnerId]))
        .with_default_display();
    assert!(notes.list.lists_using("id").is_empty());
}

#[test]
fn a_row_page_lists_the_display_first_without_repeating_it() {
    use sea_orm::IdenStatic;

    let columns = ModelAdmin::<user::Entity>::new()
        .list(|l| l.display([user::Column::Email, user::Column::Username]))
        .detail_columns();
    let names: Vec<&str> = columns.iter().map(|c| c.as_str()).collect();
    assert_eq!(names[..2], ["email", "username"]);
    assert_eq!(names.iter().filter(|n| **n == "email").count(), 1);
    assert!(names.contains(&"is_active"), "{names:?}");
}

#[test]
fn an_account_page_never_holds_its_session_version() {
    use sea_orm::IdenStatic;

    let names = |columns: Vec<user::Column>| -> Vec<&'static str> {
        columns.iter().map(|c| c.as_str()).collect()
    };
    let accounts = names(ModelAdmin::<user::Entity>::new().form_columns());
    assert!(!accounts.contains(&"session_version"), "{accounts:?}");
    assert!(!accounts.contains(&"password"), "{accounts:?}");
    for shown in ["username", "email", "is_active"] {
        assert!(accounts.contains(&shown), "{shown}");
    }
}

fn notes_site() -> AdminSite {
    AdminSite::default().register(
        ModelAdmin::<Entity>::new()
            .list(|l| l.display([Column::Id]))
            .form(|f| f.fields([Column::OwnerId])),
    )
}

#[tokio::test]
async fn a_registered_key_lists_its_rows() {
    let db = db().await;
    let reader = staff(
        pk(10),
        "notes",
        [false, true, false, false, false, false, false],
    );
    let site = notes_site();
    let page = site
        .model("notes")
        .unwrap()
        .list(&db, &reader, &ListQuery::default(), 25, 10)
        .await
        .unwrap();
    assert_eq!(page.total, 3);
}

#[test]
fn an_unknown_key_finds_no_model() {
    assert!(notes_site().model("eihwaz_sessions").is_none());
}

#[tokio::test]
async fn the_gate_still_decides_behind_the_key() {
    let db = db().await;
    let writer = staff(
        pk(10),
        "notes",
        [true, false, false, true, true, true, true],
    );
    let site = notes_site();
    let result = site
        .model("notes")
        .unwrap()
        .list(&db, &writer, &ListQuery::default(), 25, 10)
        .await;
    assert!(matches!(result, Err(AdminError::Refused(_))));
}

async fn detail_as(rights: [bool; 7], id: &str) -> Result<serde_json::Value, AdminError> {
    let db = db().await;
    let user = staff(pk(10), "notes", rights);
    notes_site()
        .model("notes")
        .unwrap()
        .detail(&db, &user, id)
        .await
}

const READ: [bool; 7] = [false, true, false, false, false, false, false];

#[tokio::test]
async fn a_row_shows_the_form_columns_and_its_key_only() {
    let row = detail_as(READ, "2").await.unwrap();
    let mut keys: Vec<&str> = row
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort();
    assert_eq!(keys, ["id", "owner_id"]);
    assert_eq!(row["id"], 2);
}

#[tokio::test]
async fn a_missing_row_is_refused_like_a_forbidden_one() {
    assert!(matches!(
        detail_as(READ, "99").await,
        Err(AdminError::Refused(_))
    ));
    let no_read = [true, false, false, true, true, true, true];
    assert!(matches!(
        detail_as(no_read, "1").await,
        Err(AdminError::Refused(_))
    ));
}

#[tokio::test]
async fn a_malformed_id_is_refused_before_any_query() {
    assert!(matches!(
        detail_as(READ, "1; DROP TABLE notes").await,
        Err(AdminError::Refused(_))
    ));
    assert!(matches!(
        detail_as(READ, "").await,
        Err(AdminError::Refused(_))
    ));
}
