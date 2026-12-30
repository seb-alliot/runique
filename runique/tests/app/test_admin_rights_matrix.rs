//! Tests: the 128 combinations of table rights through the admin's pages, as
//! a browser sends them, for an admin and for a member of a staff group, on
//! the three engines. A page is judged on its status and on the rows it
//! shows; a POST, forged whether or not a page offers it, on what the
//! database holds afterwards.
//!
//! PostgreSQL and MySQL need their Docker containers and `.env.test`; each
//! test creates its own database there again.

use axum::{extract::Path, routing::get};
use runique::{
    admin::builder::model_admin::ModelAdmin,
    app::RuniqueApp,
    auth::{
        BuiltinUserEntity, history, login,
        permissions::{group, group_rights, rights::Crud, user_groups},
        user,
    },
    config::RuniqueConfig,
    http::request::Request,
    sea_orm::{
        ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DatabaseConnection, EntityTrait,
        IntoActiveModel, QueryFilter, QueryOrder, Schema, Set,
    },
    table_runique as tables,
};
use serial_test::serial;

use crate::helpers::{db, db_isolation::isolated_url, pk::pk};

mod page {
    use runique::prelude::*;

    model! {
        RightsPage,
        table: "rights_pages",
        pk: id => i32,
        {
            author_id: Pk [nullable],
            title: text [required],
        },
        relations: {
            belongs_to: eihwaz_users via author_id [cascade],
        },
        meta: { owner: author_id, label: title },
    }
}

const KEY: &str = "rights_pages";
const ADMIN: u32 = 33;
const MEMBER: u32 = 31;
const DIRECTOR: u32 = 32;
const STRANGER: u32 = 20;
/// The staff group of the member, answered for by the director.
const GROUP: i32 = 1;

/// Far above what a PostgreSQL sequence gives a created row.
const OWN: i32 = 1_000_001;
const ANOTHER: i32 = OWN + 1;
const NOBODY: i32 = OWN + 2;
const MISSING: i32 = OWN + 3;
const ROWS: [i32; 4] = [OWN, ANOTHER, NOBODY, MISSING];

/// Bit `i` of a mask is the right `Crud::ALL[i]`.
fn has(held: u8, right: Crud) -> bool {
    Crud::ALL
        .into_iter()
        .position(|r| r == right)
        .is_some_and(|i| held >> i & 1 != 0)
}

/// A full right opens every row that exists, an `_own` right the account's.
fn opens(held: u8, full: Crud, own: Crud, id: i32) -> bool {
    id != MISSING && (has(held, full) || (has(held, own) && id == OWN))
}

#[derive(Clone, Copy)]
enum Holder {
    Account(u32),
    Group(i32),
}

impl Holder {
    fn rows(self) -> Condition {
        Condition::all().add(match self {
            Self::Account(n) => group_rights::Column::UserId.eq(pk(n)),
            Self::Group(id) => group_rights::Column::GroupId.eq(id),
        })
    }
}

/// `holder`'s rights on the pages, replaced with `held`, both columns ticked.
async fn grant(db: &DatabaseConnection, holder: Holder, held: u8) {
    group_rights::Entity::delete_many()
        .filter(holder.rows())
        .exec(db)
        .await
        .unwrap();
    let (group_id, account) = match holder {
        Holder::Account(n) => (None, Some(n)),
        Holder::Group(id) => (Some(id), None),
    };
    let row = |column: &str, held: u8| group_rights::ActiveModel {
        group_id: Set(group_id),
        user_id: Set(account.map(pk)),
        resource_key: Set(KEY.into()),
        column_name: Set(column.into()),
        can_create: Set(has(held, Crud::Create)),
        can_read: Set(has(held, Crud::Read)),
        can_read_own: Set(has(held, Crud::ReadOwn)),
        can_update: Set(has(held, Crud::Update)),
        can_update_own: Set(has(held, Crud::UpdateOwn)),
        can_delete: Set(has(held, Crud::Delete)),
        can_delete_own: Set(has(held, Crud::DeleteOwn)),
        ..Default::default()
    };
    let every_column_right = 0b000_1011;
    group_rights::Entity::insert_many([
        row("", held),
        row("author_id", every_column_right),
        row("title", every_column_right),
    ])
    .exec(db)
    .await
    .unwrap();
}

/// The three pages as every request finds them, the first one `owner`'s.
async fn put_pages(db: &DatabaseConnection, owner: u32) {
    page::Entity::delete_many().exec(db).await.unwrap();
    let row = |id: i32, author: Option<u32>, title: &str| page::ActiveModel {
        id: Set(id),
        author_id: Set(author.map(pk)),
        title: Set(title.into()),
    };
    page::Entity::insert_many([
        row(OWN, Some(owner), "my-page"),
        row(ANOTHER, Some(STRANGER), "their-page"),
        row(NOBODY, None, "free-page"),
    ])
    .exec(db)
    .await
    .unwrap();
}

/// The pages in the database, by id: their title.
async fn titles(db: &DatabaseConnection) -> Vec<(i32, String)> {
    page::Entity::find()
        .order_by_asc(page::Column::Id)
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.id, row.title))
        .collect()
}

fn seeded() -> Vec<(i32, String)> {
    [
        (OWN, "my-page"),
        (ANOTHER, "their-page"),
        (NOBODY, "free-page"),
    ]
    .map(|(id, title)| (id, title.to_string()))
    .to_vec()
}

async fn sign_in(Path(n): Path<u32>, req: Request) -> &'static str {
    let user = BuiltinUserEntity::find_by_id(&req.engine.db, pk(n))
        .await
        .expect("seeded account");
    login(&req.session, &user, None, false)
        .await
        .expect("login");
    "ok"
}

async fn seed(db: &DatabaseConnection) {
    for table in [
        tables::create_eihwaz_users_table(),
        tables::create_eihwaz_groups_table(),
        tables::create_eihwaz_users_groups_table(),
        tables::create_eihwaz_rights_table(),
        tables::create_eihwaz_history_table(),
        tables::create_eihwaz_sessions_table(),
        tables::create_eihwaz_reset_tokens_table(),
        Schema::new(db.get_database_backend()).create_table_from_entity(page::Entity),
    ] {
        db.execute(&table).await.unwrap();
    }
    let now = chrono::Utc::now().naive_utc();
    for (n, name) in [
        (STRANGER, "stranger"),
        (MEMBER, "member"),
        (DIRECTOR, "director"),
        (ADMIN, "admin"),
    ] {
        user::Model {
            id: pk(n),
            username: name.into(),
            email: format!("{name}@example.com"),
            password: "x".into(),
            is_active: true,
            is_director: n == DIRECTOR,
            is_admin: n == ADMIN,
            is_superuser: false,
            created_at: None,
            updated_at: None,
            activated_at: Some(now),
            session_version: 0,
        }
        .into_active_model()
        .reset_all()
        .insert(db)
        .await
        .unwrap();
    }
    group::ActiveModel {
        id: Set(GROUP),
        name: Set("staff".into()),
        is_staff: Set(true),
        manager_id: Set(pk(DIRECTOR)),
        taken_back_by: Set(None),
        is_active: Set(true),
    }
    .insert(db)
    .await
    .unwrap();
    user_groups::Entity::insert(user_groups::ActiveModel {
        user_id: Set(pk(MEMBER)),
        group_id: Set(GROUP),
    })
    .exec_without_returning(db)
    .await
    .unwrap();
    history::Entity::insert(history::ActiveModel {
        resource_key: Set(KEY.into()),
        object_pk: Set(OWN.to_string()),
        object_repr: Set("traced-page".into()),
        action: Set("update".into()),
        user_id: Set(pk(STRANGER)),
        username: Set("stranger".into()),
        created_at: Set(now),
        summary: Set(Some(
            r#"{"title":{"old":"old-title","new":"new-title"}}"#.into(),
        )),
        ..Default::default()
    })
    .exec(db)
    .await
    .unwrap();
}

/// The app on a free port, on this database.
async fn spawn(db: &DatabaseConnection) -> String {
    seed(db).await;
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    let app = RuniqueApp::builder(config)
        .with_database(db.clone())
        .routes(runique::urlpatterns! {
            "/sign-in/{n}" => get(sign_in), name = "rights_matrix_sign_in",
        })
        .static_files(|s| s.enabled(false))
        .with_admin(|a| {
            a.path("/admin").site(|s| {
                s.register(ModelAdmin::<page::Entity>::new().list(|l| {
                    l.display([page::Column::Title])
                        .action(page::Column::Title, "grouped", "Group")
                }))
            })
        })
        .build()
        .await
        .expect("app");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app.router).await.unwrap() });
    format!("http://{addr}")
}

/// A signed-in browser, and the CSRF token of its session.
struct Browser {
    client: reqwest::Client,
    base: String,
    token: String,
}

impl Browser {
    async fn signed_in(base: &str, n: u32) -> Self {
        let client = reqwest::Client::builder()
            .cookie_store(true)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let mut browser = Self {
            client,
            base: base.into(),
            token: String::new(),
        };
        assert_eq!(
            browser.get(&format!("/sign-in/{n}")).await,
            (200, "ok".into())
        );
        let (_, dashboard) = browser.get("/admin/").await;
        let input = dashboard
            .split("<input")
            .find(|input| input.contains("name=\"csrf_token\""))
            .expect("a token on the dashboard");
        let value = input.split_once("value=\"").unwrap().1;
        browser.token = value.split_once('"').unwrap().0.into();
        browser
    }

    async fn get(&self, path: &str) -> (u16, String) {
        let answer = self
            .client
            .get(format!("{}{path}", self.base))
            .send()
            .await
            .unwrap();
        (answer.status().as_u16(), answer.text().await.unwrap())
    }

    async fn post(&self, path: &str, form: &str, fields: &[(&str, &str)]) -> u16 {
        let mut body = vec![("csrf_token", self.token.as_str()), ("runique_form", form)];
        body.extend_from_slice(fields);
        let answer = self
            .client
            .post(format!("{}{path}", self.base))
            .form(&body)
            .send()
            .await
            .unwrap();
        let status = answer.status().as_u16();
        assert!(status < 400, "POST {path}: {status}");
        status
    }
}

/// Every page and every POST of the model, for the account `n` holding `held`.
async fn every_page(db: &DatabaseConnection, browser: &Browser, n: u32, held: u8, who: &str) {
    let readable = |id| opens(held, Crud::Read, Crud::ReadOwn, id);
    let reads = has(held, Crud::Read) || has(held, Crud::ReadOwn);
    let writes = has(held, Crud::Update) || has(held, Crud::UpdateOwn);
    let deletes = has(held, Crud::Delete) || has(held, Crud::DeleteOwn);
    let status = |open: bool| if open { 200 } else { 303 };
    let link = |path: &str| path.replace('/', "&#x2F;");
    let links_to = |page: &str, path: &str| page.contains(path) || page.contains(&link(path));

    let (code, list) = browser.get("/admin/rights_pages/list").await;
    assert_eq!(code, status(reads), "{who}: list");
    for (id, title) in seeded() {
        assert_eq!(list.contains(&title), readable(id), "{who}: list, {title}");
    }
    if reads {
        for (path, offered) in [
            ("/admin/rights_pages/create", has(held, Crud::Create)),
            ("/admin/rights_pages/1000001/edit", writes && readable(OWN)),
            ("data-bulk-action=\"delete\"", deletes),
        ] {
            assert_eq!(links_to(&list, path), offered, "{who}: list offers {path}");
        }
    }

    // The history opens to who reads the whole table.
    let (code, entry) = browser.get("/admin/history/1").await;
    assert_eq!(code, status(has(held, Crud::Read)), "{who}: history entry");
    assert_eq!(entry.contains("new-title"), has(held, Crud::Read), "{who}");
    let (_, history) = browser.get("/admin/history?user=stranger").await;
    assert_eq!(
        history.contains("traced-page"),
        has(held, Crud::Read),
        "{who}"
    );

    let (code, _) = browser.get("/admin/rights_pages/create").await;
    assert_eq!(code, status(has(held, Crud::Create)), "{who}: create page");
    let forged = pk(STRANGER).to_string();
    let fields = [("title", "created"), ("author_id", forged.as_str())];
    browser
        .post("/admin/rights_pages/create", "admin_create", &fields)
        .await;
    let created = page::Entity::find()
        .filter(page::Column::Title.eq("created"))
        .all(db)
        .await
        .unwrap();
    assert_eq!(
        created.len(),
        usize::from(has(held, Crud::Create)),
        "{who}: create"
    );
    for row in created {
        assert_eq!(
            row.author_id,
            Some(pk(n)),
            "{who}: the creator owns the page"
        );
        page::Entity::delete_by_id(row.id).exec(db).await.unwrap();
    }

    for id in ROWS {
        let who = format!("{who}, page {id}");
        let updates = opens(held, Crud::Update, Crud::UpdateOwn, id);
        let removes = opens(held, Crud::Delete, Crud::DeleteOwn, id);
        let model = "/admin/rights_pages";

        let (code, detail) = browser.get(&format!("{model}/{id}/detail")).await;
        assert_eq!(code, status(readable(id)), "{who}: detail");
        if readable(id) {
            assert_eq!(
                links_to(&detail, &format!("{model}/{id}/edit")),
                writes,
                "{who}"
            );
            assert_eq!(
                links_to(&detail, &format!("{model}/{id}/delete")),
                deletes,
                "{who}"
            );
        }
        let (code, _) = browser.get(&format!("{model}/{id}/edit")).await;
        assert_eq!(code, status(updates && readable(id)), "{who}: edit page");

        // What the database must hold after each POST: `None`, the row gone.
        let after = async |title: Option<&str>, what: &str| {
            let mut rows = seeded();
            match title {
                Some(title) => rows
                    .iter_mut()
                    .filter(|(row, _)| *row == id)
                    .for_each(|(_, t)| *t = title.into()),
                None => rows.retain(|(row, _)| *row != id),
            }
            let now = titles(db).await;
            assert_eq!(now, rows, "{who}: {what}");
            if now != seeded() {
                put_pages(db, n).await;
            }
        };
        let kept = seeded()
            .into_iter()
            .find(|(row, _)| *row == id)
            .map(|(_, title)| title);
        let kept = kept.as_deref();

        browser
            .post(
                &format!("{model}/{id}/edit"),
                "admin_update",
                &[("title", "edited")],
            )
            .await;
        after(
            if updates && reads {
                Some("edited")
            } else {
                kept
            },
            "edit",
        )
        .await;

        browser
            .post(&format!("{model}/{id}/delete"), "admin_delete", &[])
            .await;
        after(if removes { None } else { kept }, "delete").await;

        let key = id.to_string();
        for (action, allowed) in [("a0", updates), ("delete", removes)] {
            let fields = [("ids", key.as_str()), ("bulk_action", action)];
            browser
                .post(&format!("{model}/bulk"), "admin_bulk", &fields)
                .await;
            let changed = if action == "a0" {
                Some("grouped")
            } else {
                None
            };
            after(if allowed { changed } else { kept }, action).await;
        }
    }
}

/// The admin's own grid and the member's group go through the 128 masks,
/// each applied to the next request of a session already open.
async fn every_mask_through_the_pages(db: DatabaseConnection) {
    let base = spawn(&db).await;
    for (n, holder, who) in [
        (ADMIN, Holder::Account(ADMIN), "admin"),
        (MEMBER, Holder::Group(GROUP), "member"),
    ] {
        put_pages(&db, n).await;
        let browser = Browser::signed_in(&base, n).await;
        for held in 0..128u8 {
            grant(&db, holder, held).await;
            every_page(&db, &browser, n, held, &format!("{who} {held:07b}")).await;
        }
    }
}

/// The 128 grids a director ticks on an admin's page, then on a group's:
/// the database holds what was ticked, and nothing when nothing is.
async fn every_mask_from_the_grid(db: DatabaseConnection) {
    let base = spawn(&db).await;
    let browser = Browser::signed_in(&base, DIRECTOR).await;
    for (holder, path) in [
        (
            Holder::Account(ADMIN),
            format!("/admin/users/{}/rights", pk(ADMIN)),
        ),
        (
            Holder::Group(GROUP),
            format!("/admin/groups/{GROUP}/rights"),
        ),
    ] {
        assert_eq!(browser.get(&path).await.0, 200, "{path}");
        for asked in 0..128u8 {
            let names: Vec<String> = Crud::ALL
                .into_iter()
                .filter(|right| has(asked, *right))
                .map(|right| format!("t__{KEY}__{}", right.name()))
                .collect();
            let boxes: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "on")).collect();
            browser.post(&path, "admin_rights", &boxes).await;
            let stored = group_rights::Entity::find()
                .filter(holder.rows())
                .all(&db)
                .await
                .unwrap();
            assert_eq!(stored.len(), usize::from(asked != 0), "{path} {asked:07b}");
            for row in stored {
                let now = [
                    row.can_create,
                    row.can_read,
                    row.can_read_own,
                    row.can_update,
                    row.can_update_own,
                    row.can_delete,
                    row.can_delete_own,
                ];
                assert_eq!(now, Crud::ALL.map(|right| has(asked, right)), "{path}");
            }
        }
    }
}

/// An empty database of this test's own. `None` when `key` isn't set.
async fn docker(key: &str, name: &str) -> Option<DatabaseConnection> {
    let Some(shared) = isolated_url(key).await else {
        eprintln!("SKIPPED: {key} is not set");
        return None;
    };
    let (server, rest) = shared.rsplit_once('/').expect("a database in the URL");
    let name = format!("{}_{name}", rest.split('?').next().unwrap_or(rest));
    let admin = runique::sea_orm::Database::connect(&shared)
        .await
        .expect("reachable");
    db::exec(&admin, &format!("DROP DATABASE IF EXISTS {name}")).await;
    db::exec(&admin, &format!("CREATE DATABASE {name}")).await;
    admin.close().await.unwrap();
    let own = runique::sea_orm::Database::connect(format!("{server}/{name}"))
        .await
        .unwrap();
    Some(own)
}

#[tokio::test]
#[serial]
async fn every_mask_through_the_pages_on_sqlite() {
    every_mask_through_the_pages(db::fresh_db().await).await;
}

#[tokio::test]
#[serial]
async fn every_mask_from_the_grid_on_sqlite() {
    every_mask_from_the_grid(db::fresh_db().await).await;
}

#[cfg(feature = "postgres")]
#[tokio::test]
#[serial]
async fn every_mask_through_the_pages_on_postgres() {
    if let Some(db) = docker("DATABASE_URL_PG", "rights_pages").await {
        every_mask_through_the_pages(db).await;
    }
}

#[cfg(feature = "postgres")]
#[tokio::test]
#[serial]
async fn every_mask_from_the_grid_on_postgres() {
    if let Some(db) = docker("DATABASE_URL_PG", "rights_grid").await {
        every_mask_from_the_grid(db).await;
    }
}

#[cfg(feature = "mysql")]
#[tokio::test]
#[serial]
async fn every_mask_through_the_pages_on_mysql() {
    if let Some(db) = docker("DATABASE_URL_MYSQL", "rights_pages").await {
        every_mask_through_the_pages(db).await;
    }
}

#[cfg(feature = "mysql")]
#[tokio::test]
#[serial]
async fn every_mask_from_the_grid_on_mysql() {
    if let Some(db) = docker("DATABASE_URL_MYSQL", "rights_grid").await {
        every_mask_from_the_grid(db).await;
    }
}
