use serial_test::serial;
use tracing::Level;
use tracing_test::traced_test;

use super::{RegisteredModel, log_crud};
use crate::{
    admin::builder::{model_admin::ModelAdmin, site::AdminSite},
    auth::{
        gate::test_support::fixtures::{
            as_rank,
            note::{Column, Entity},
            pk, staff,
        },
        permissions::rank::Rank,
        user,
    },
    log::{RuniqueLog, log_init, reset_log_for_test},
    translation::t,
};

/// `[create, read, read_own, update, delete, update_own, delete_own]`, as `staff` takes them.
const NAMES: [&str; 7] = [
    "create",
    "read",
    "read_own",
    "update",
    "delete",
    "update_own",
    "delete_own",
];

#[traced_test]
#[test]
#[serial]
fn a_write_is_traced_on_the_crud_channel_with_its_outcome() {
    reset_log_for_test();
    log_init(RuniqueLog::new().admin(|a| a.crud(Level::INFO)));
    log_crud("notes", runique_i18n::keys::admin::log::LIST);
    reset_log_for_test();
    assert!(logs_contain(&t(runique_i18n::keys::admin::log::WRITE)));
    assert!(logs_contain("notes"));
    assert!(logs_contain(&t(runique_i18n::keys::admin::log::LIST)));
}

#[traced_test]
#[test]
#[serial]
fn a_write_is_not_traced_when_the_crud_channel_is_off() {
    reset_log_for_test();
    log_init(RuniqueLog::new().admin(|a| a.list(Level::INFO)));
    log_crud("notes", runique_i18n::keys::admin::log::LIST);
    reset_log_for_test();
    assert!(!logs_contain(&t(runique_i18n::keys::admin::log::WRITE)));
}

#[test]
fn a_model_is_visible_through_any_single_right_and_through_none() {
    let admin = ModelAdmin::<Entity>::new();
    let none = staff(pk(10), "notes", [false; 7]);
    assert!(!admin.visible_to(&none), "no right: not listed");
    for (i, name) in NAMES.iter().enumerate() {
        let mut rights = [false; 7];
        rights[i] = true;
        let user = staff(pk(10), "notes", rights);
        assert!(admin.visible_to(&user), "{name} alone lists the model");
    }
}

#[test]
fn a_right_on_another_model_does_not_list_this_one() {
    let admin = ModelAdmin::<Entity>::new();
    let user = staff(pk(10), "elsewhere", [true; 7]);
    assert!(!admin.visible_to(&user));
}

#[test]
fn the_superuser_and_the_director_see_every_model_a_plain_admin_sees_none_granted() {
    let admin = ModelAdmin::<Entity>::new();
    assert!(admin.visible_to(&as_rank(30, Rank::Superuser)));
    assert!(admin.visible_to(&as_rank(32, Rank::Director)));
    assert!(
        !admin.visible_to(&as_rank(33, Rank::Admin)),
        "no right ticked"
    );
    assert!(!admin.visible_to(&as_rank(31, Rank::Member)), "no group");
}

/// A table that looks like the accounts' on all but one point.
macro_rules! lookalike {
    ($m:ident, $table:tt, $key:expr, $account:tt, $framework:tt, [$($secret:ident),*]) => {
        mod $m {
            use sea_orm::entity::prelude::*;

            #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
            #[sea_orm(table_name = $table)]
            pub struct Model {
                #[sea_orm(primary_key)]
                pub id: i32,
                pub password: String,
            }

            #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
            pub enum Relation {}

            impl ActiveModelBehavior for ActiveModel {}

            #[derive(serde::Serialize, Debug, Clone)]
            #[serde(transparent)]
            pub struct LookForm {
                pub form: crate::forms::Forms,
            }

            impl crate::forms::FormAccess for LookForm {
                fn register_fields(_form: &mut crate::forms::Forms) {}
                crate::impl_form_access!();
            }

            impl crate::forms::RuniqueForm for LookForm {}

            impl crate::forms::FormEntity for LookForm {
                type Entity = Entity;
            }

            impl crate::auth::model_meta::ModelMeta for Entity {
                const KEY: &'static str = $key;
                const IS_ACCOUNT_TABLE: bool = $account;
                const IS_FRAMEWORK_TABLE: bool = $framework;
                const SECRET: &'static [Column] = &[$(Column::$secret),*];
                type Form = LookForm;
                fn schema() -> &'static crate::schema::ModelSchema {
                    static SCHEMA: std::sync::LazyLock<crate::schema::ModelSchema> =
                        std::sync::LazyLock::new(|| {
                            crate::schema::ModelSchema::new("Look")
                                .table_name($table)
                                .primary_key(
                                    crate::schema::PrimaryKeyDef::new("id")
                                        .i32()
                                        .auto_increment(),
                                )
                                .column(crate::schema::ColumnDef::new("password").string().required())
                                .build()
                                .unwrap()
                        });
                    &SCHEMA
                }
            }
        }
    };
}

const USERS_KEY: &str = crate::auth::constants::resource_key::USERS;

lookalike!(
    same,
    "eihwaz_users",
    super::USERS_KEY,
    true,
    true,
    [Password]
);
lookalike!(
    other_table,
    "other_users",
    super::USERS_KEY,
    true,
    true,
    [Password]
);
lookalike!(other_key, "eihwaz_users", "other", true, true, [Password]);
lookalike!(
    not_account,
    "eihwaz_users",
    super::USERS_KEY,
    false,
    true,
    [Password]
);
lookalike!(
    not_framework,
    "eihwaz_users",
    super::USERS_KEY,
    true,
    false,
    [Password]
);
lookalike!(no_secret, "eihwaz_users", super::USERS_KEY, true, true, []);

lookalike!(rights_key, "rights", "rights", false, false, []);
lookalike!(
    memberships_key,
    "users_groups",
    "users_groups",
    false,
    false,
    []
);

/// A project table named like a key of the framework: its rights would be
/// those of the framework's table.
#[test]
fn a_model_with_a_key_of_the_framework_is_refused() {
    let site = AdminSite::default()
        .register(ModelAdmin::<rights_key::Entity>::new())
        .register(ModelAdmin::<memberships_key::Entity>::new());
    let refused: Vec<_> = site
        .check()
        .into_iter()
        .filter(|e| e.contains("belongs to a table of the framework"))
        .collect();
    assert_eq!(refused.len(), 2, "{refused:?}");
}

/// The five conditions, each failing alone, and the accounts' own table.
#[test]
fn only_a_table_meeting_all_five_conditions_keeps_the_account_rules() {
    assert!(ModelAdmin::<user::Entity>::new().keeps_account_rules());
    assert!(ModelAdmin::<same::Entity>::new().keeps_account_rules());
    assert!(!ModelAdmin::<other_table::Entity>::new().keeps_account_rules());
    assert!(!ModelAdmin::<other_key::Entity>::new().keeps_account_rules());
    assert!(!ModelAdmin::<not_account::Entity>::new().keeps_account_rules());
    assert!(!ModelAdmin::<not_framework::Entity>::new().keeps_account_rules());
    assert!(!ModelAdmin::<no_secret::Entity>::new().keeps_account_rules());
    assert!(!ModelAdmin::<Entity>::new().keeps_account_rules());
}

/// A model with a list field: no column, its values read apart.
mod shelf {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "edit_shelves")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub title: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(serde::Serialize, Debug, Clone)]
    #[serde(transparent)]
    pub struct ShelfForm {
        pub form: crate::forms::Forms,
    }

    impl crate::forms::FormAccess for ShelfForm {
        fn register_fields(form: &mut crate::forms::Forms) {
            form.field(&crate::forms::fields::TextField::text("title"));
            form.field(&crate::forms::fields::TextField::text("genres"));
        }
        crate::impl_form_access!();
    }

    impl crate::forms::RuniqueForm for ShelfForm {}

    impl crate::forms::FormEntity for ShelfForm {
        type Entity = Entity;
    }

    impl crate::auth::model_meta::ModelMeta for Entity {
        const KEY: &'static str = "shelves";
        const LISTS: &'static [&'static str] = &["genres"];
        type Form = ShelfForm;
        fn schema() -> &'static crate::schema::ModelSchema {
            static SCHEMA: std::sync::LazyLock<crate::schema::ModelSchema> =
                std::sync::LazyLock::new(|| {
                    crate::schema::ModelSchema::new("Shelf")
                        .table_name("edit_shelves")
                        .primary_key(
                            crate::schema::PrimaryKeyDef::new("id")
                                .i32()
                                .auto_increment(),
                        )
                        .column(crate::schema::ColumnDef::new("title").string().required())
                        .build()
                        .unwrap()
                });
            &SCHEMA
        }
        fn list_values<C>(
            key: i32,
            db: &C,
        ) -> impl std::future::Future<Output = Result<Vec<(&'static str, String)>, sea_orm::DbErr>> + Send
        where
            C: sea_orm::ConnectionTrait,
        {
            let _ = (key, db);
            async { Ok(vec![("genres", "Roman,Policier".to_string())]) }
        }
    }
}

/// A GET request on a database holding `conn`'s tables.
fn get_request(conn: sea_orm::DatabaseConnection) -> crate::http::request::Request {
    use std::sync::Arc;

    let engine = Arc::new(crate::engine::RuniqueEngine::new(
        crate::config::RuniqueConfig::default(),
        tera::Tera::default(),
        conn,
    ));
    let session =
        tower_sessions::Session::new(None, Arc::new(tower_sessions::MemoryStore::default()), None);
    crate::http::request::Request::new(
        engine,
        session,
        crate::security::csrf::CsrfToken("ab".repeat(32)),
        axum::http::Method::GET,
    )
}

fn shown_page(outcome: Result<super::FormOutcome, super::AdminError>) -> serde_json::Value {
    match outcome {
        Ok(super::FormOutcome::Show(page)) => page,
        Ok(_) => panic!("a GET shows the form"),
        Err(error) => panic!("{error:?}"),
    }
}

/// The edit page fills a list field from the list's own values.
#[tokio::test]
async fn the_edit_page_fills_a_list_field_from_its_values() {
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Schema, Set};

    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(shelf::Entity))
        .await
        .unwrap();
    shelf::ActiveModel {
        id: Set(1),
        title: Set("Rayon".into()),
    }
    .insert(&conn)
    .await
    .unwrap();
    let req = get_request(conn);
    let user = as_rank(30, Rank::Superuser);
    let admin = ModelAdmin::<shelf::Entity>::new();

    let page = shown_page(admin.edit(&req, &user, "1").await);
    assert_eq!(page["fields"]["genres"]["value"], "Roman,Policier");
    assert_eq!(page["fields"]["title"]["value"], "Rayon");
}

/// A model without list field: the page is the row's, nothing more.
#[tokio::test]
async fn the_edit_page_of_a_model_without_list_fields_adds_none() {
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Schema, Set};

    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(Entity))
        .await
        .unwrap();
    crate::auth::gate::test_support::fixtures::note::ActiveModel {
        id: Set(1),
        owner_id: Set(Some(pk(10))),
    }
    .insert(&conn)
    .await
    .unwrap();
    let req = get_request(conn);
    let user = as_rank(30, Rank::Superuser);
    let admin = ModelAdmin::<Entity>::new();

    let page = shown_page(admin.edit(&req, &user, "1").await);
    assert!(page["fields"].get("genres").is_none());
    assert!(page["fields"].get("owner_id").is_some());
}

#[test]
fn the_row_page_orders_every_column_but_the_secret_ones() {
    let admin = ModelAdmin::<Entity>::new();
    assert_eq!(admin.detail_order(), ["id", "owner_id"]);
    let declared = ModelAdmin::<Entity>::new().form(|f| f.fields([Column::OwnerId]));
    assert_eq!(declared.detail_order(), ["owner_id", "id"]);
}

#[test]
fn a_column_shows_the_label_declared_for_it_else_its_name() {
    let admin = ModelAdmin::<Entity>::new().form(|f| {
        f.fields([Column::OwnerId])
            .labels([(Column::OwnerId, "Owner")])
    });
    assert_eq!(admin.column_label("owner_id"), "Owner");
    assert_eq!(admin.column_label("created_at"), "Created at");
}

#[test]
fn a_model_without_a_rich_text_field_has_no_rich_column() {
    assert!(ModelAdmin::<Entity>::new().rich_columns().is_empty());
}
