//! Tests: a model whose primary key is made of several of its fields, through
//! the admin's own pages: every link, form and write names its row by the
//! whole key.

use axum::{extract::Path, routing::get};
use runique::{
    admin::builder::model_admin::ModelAdmin,
    app::RuniqueApp,
    auth::{BuiltinUserEntity, login},
    config::RuniqueConfig,
    http::request::Request,
    sea_orm::{DatabaseConnection, EntityTrait, QueryOrder},
};
use serial_test::serial;

use crate::helpers::{
    db,
    framework_tables::{
        GROUPES_DDL, GROUPES_DROITS_DDL, HISTORY_DDL, RESET_TOKENS_DDL, SESSIONS_DDL, USERS_DDL,
        USERS_GROUPES_DDL,
    },
    pk::{pk, pk_sql_literal},
};

mod day {
    use runique::prelude::*;

    model! {
        DayStat,
        table: "day_stats",
        pk: (guild, day, slot),
        {
            guild: text [required],
            day: date [required],
            slot: int [required],
            messages: int [required],
        }
    }
}

const SUPERUSER: u32 = 1;
const ADMIN: u32 = 2;

/// The two rows seeded, as an address names them. The guild of the second
/// holds what an address and a list separated by commas both give a meaning.
const FIRST: &str = "111~2026-12-20~1";
const SECOND: &str = "a.2fb.2c.7e.3f~2026-12-20~1";

async fn sign_in(Path(n): Path<u32>, req: Request) -> &'static str {
    let user = BuiltinUserEntity::find_by_id(&req.engine.db, pk(n))
        .await
        .expect("seeded account");
    login(&req.session, &user, None, false)
        .await
        .expect("login");
    "ok"
}

/// The app on a free port, and its database.
async fn spawn() -> (String, DatabaseConnection) {
    let dbc = db::fresh_db().await;
    for ddl in [
        USERS_DDL,
        GROUPES_DDL,
        GROUPES_DROITS_DDL,
        USERS_GROUPES_DDL,
        HISTORY_DDL,
        RESET_TOKENS_DDL,
        SESSIONS_DDL,
        "CREATE TABLE day_stats (guild TEXT NOT NULL, day TEXT NOT NULL, slot INTEGER NOT NULL, \
         messages INTEGER NOT NULL, PRIMARY KEY (guild, day, slot))",
        "INSERT INTO day_stats VALUES ('111', '2026-12-20', 1, 50), ('a/b,~?', '2026-12-20', 1, 7)",
    ] {
        db::exec(&dbc, ddl).await;
    }
    db::exec(
        &dbc,
        &format!(
            "INSERT INTO eihwaz_users \
             (id, username, email, password, is_active, is_admin, is_superuser, activated_at) VALUES \
             ({}, 'carol', 'carol@example.com', 'x', 1, 0, 1, '2026-01-01 00:00:00'), \
             ({}, 'alice', 'alice@example.com', 'x', 1, 1, 0, '2026-01-01 00:00:00')",
            pk_sql_literal(SUPERUSER),
            pk_sql_literal(ADMIN)
        ),
    )
    .await;
    // The admin may do everything, but read only the day and the slot.
    db::exec(
        &dbc,
        &format!(
            "INSERT INTO eihwaz_groupes_droits \
             (groupe_id, user_id, resource_key, colonne, can_create, can_read, can_update, can_delete) VALUES \
             (NULL, {admin}, 'day_stats', '', 1, 1, 1, 1), \
             (NULL, {admin}, 'day_stats', 'day', 1, 1, 1, 0), \
             (NULL, {admin}, 'day_stats', 'slot', 1, 1, 1, 0)",
            admin = pk_sql_literal(ADMIN)
        ),
    )
    .await;

    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    let app = RuniqueApp::builder(config)
        .with_database(dbc.clone())
        .routes(runique::urlpatterns! {
            "/sign-in/{n}" => get(sign_in), name = "several_key_sign_in",
        })
        .static_files(|s| s.enabled(false))
        .with_admin(|a| {
            a.path("/secret-admin").site(|s| {
                s.register(ModelAdmin::<day::Entity>::new().list(|l| {
                    l.display([
                        day::Column::Guild,
                        day::Column::Day,
                        day::Column::Slot,
                        day::Column::Messages,
                    ])
                    .action(day::Column::Messages, 0, "Zero")
                }))
            })
        })
        .build()
        .await
        .expect("app");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app.router).await.unwrap() });
    (format!("http://{addr}/secret-admin/day_stats"), dbc)
}

async fn signed_in(model: &str, n: u32) -> reqwest::Client {
    let client = reqwest::Client::builder()
        .cookie_store(true)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let base = model.strip_suffix("/secret-admin/day_stats").unwrap();
    assert_eq!(page(&client, &format!("{base}/sign-in/{n}")).await, "ok");
    client
}

/// The page, its escaped slashes put back.
async fn page(client: &reqwest::Client, url: &str) -> String {
    let answer = client.get(url).send().await.unwrap();
    answer.text().await.unwrap().replace("&#x2F;", "/")
}

/// Posts `fields` to `url` with the token and the form's name found on `from`.
async fn post(
    client: &reqwest::Client,
    from: &str,
    url: &str,
    fields: &[(&str, &str)],
) -> reqwest::Response {
    let shown = page(client, from).await;
    let token = hidden_value(&shown, "csrf_token").expect("a CSRF token");
    let name = hidden_value(&shown, "runique_form").expect("the form's name");
    let mut body = vec![("csrf_token", token.as_str())];
    if !fields.iter().any(|(name, _)| *name == "runique_form") {
        body.push(("runique_form", name.as_str()));
    }
    body.extend_from_slice(fields);
    client.post(url).form(&body).send().await.unwrap()
}

/// The value of the hidden input called `name`.
fn hidden_value(page: &str, name: &str) -> Option<String> {
    let input = page
        .split("<input")
        .find(|input| input.contains(&format!("name=\"{name}\"")))?;
    let value = input.split_once("value=\"")?.1;
    Some(value.split_once('"')?.0.to_string())
}

/// Every row, as `guild|day|slot|messages`.
async fn rows(db: &DatabaseConnection) -> Vec<String> {
    day::Entity::find()
        .order_by_asc(day::Column::Guild)
        .order_by_asc(day::Column::Day)
        .order_by_asc(day::Column::Slot)
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|r| format!("{}|{}|{}|{}", r.guild, r.day, r.slot, r.messages))
        .collect()
}

const SEEDED: [&str; 2] = ["111|2026-12-20|1|50", "a/b,~?|2026-12-20|1|7"];

#[tokio::test]
#[serial]
async fn the_list_shows_the_key_and_links_each_row_by_it() {
    let (model, _) = spawn().await;
    let client = signed_in(&model, SUPERUSER).await;
    let list = page(&client, &format!("{model}/list")).await;
    for key in [FIRST, SECOND] {
        assert!(
            list.contains(&format!("/secret-admin/day_stats/{key}/detail")),
            "{key} is linked"
        );
    }
    assert!(list.contains("a/b,~?"), "the key's columns are shown");
}

#[tokio::test]
#[serial]
async fn the_edit_page_locks_the_key_and_writes_the_row_it_names() {
    for (key, expected) in [
        (FIRST, ["111|2026-12-20|1|99", SEEDED[1]]),
        (SECOND, [SEEDED[0], "a/b,~?|2026-12-20|1|99"]),
    ] {
        let (model, db) = spawn().await;
        let client = signed_in(&model, SUPERUSER).await;
        let edit = format!("{model}/{key}/edit");
        // The key sent with the form is never read: the address names the row.
        let saved = post(
            &client,
            &edit,
            &edit,
            &[
                ("guild", "stolen"),
                ("day", "2020-01-01"),
                ("slot", "5"),
                ("messages", "99"),
            ],
        )
        .await;
        assert_eq!(saved.status(), reqwest::StatusCode::SEE_OTHER, "{key}");
        assert_eq!(rows(&db).await, expected, "{key}");
    }
}

/// Refused like any row that doesn't exist: back to the dashboard.
#[tokio::test]
#[serial]
async fn an_address_that_names_no_row_is_not_found() {
    let (model, db) = spawn().await;
    let client = signed_in(&model, SUPERUSER).await;
    for key in [
        "111",
        "111~2026-12-20",
        "111~2026-12-20~1~1",
        "111~2026-12-20~x",
        "111~yesterday~1",
        "111~2026-12-21~1",
        "a%2Fb,~~%3F~2026-12-20~1",
    ] {
        for view in ["detail", "edit"] {
            let answer = client
                .get(format!("{model}/{key}/{view}"))
                .send()
                .await
                .unwrap();
            assert_eq!(
                answer.status(),
                reqwest::StatusCode::SEE_OTHER,
                "{key}/{view}"
            );
            assert_eq!(
                answer.headers().get("location").unwrap(),
                "/secret-admin/",
                "{key}/{view}"
            );
        }
    }
    assert_eq!(rows(&db).await, SEEDED);
}

#[tokio::test]
#[serial]
async fn a_row_is_created_with_its_key_and_a_taken_one_is_refused_whole() {
    let (model, db) = spawn().await;
    let client = signed_in(&model, SUPERUSER).await;
    let create = format!("{model}/create");
    let send = async |guild: &str, day: &str| {
        post(
            &client,
            &create,
            &create,
            &[
                ("guild", guild),
                ("day", day),
                ("slot", "1"),
                ("messages", "3"),
            ],
        )
        .await
    };

    // The same guild on another day, the same day for another guild.
    for (guild, day) in [("111", "2026-12-21"), ("222", "2026-12-20")] {
        let created = send(guild, day).await;
        assert_eq!(created.status(), reqwest::StatusCode::SEE_OTHER, "{guild}");
    }
    assert_eq!(rows(&db).await.len(), 4);

    let taken = send("111", "2026-12-20").await;
    assert_ne!(taken.status(), reqwest::StatusCode::SEE_OTHER);
    // The admin gives its one refusal; the database's reason stays in the logs.
    let message =
        runique::translation::t(runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED);
    let shown = taken.text().await.unwrap();
    assert!(shown.contains(message.as_ref()), "{shown}");
    assert_eq!(rows(&db).await.len(), 4);
}

#[tokio::test]
#[serial]
async fn a_delete_takes_the_named_row_alone_and_the_history_keeps_its_key() {
    let (model, db) = spawn().await;
    let client = signed_in(&model, SUPERUSER).await;
    let deleted = post(
        &client,
        &format!("{model}/{SECOND}/detail"),
        &format!("{model}/{SECOND}/delete"),
        &[],
    )
    .await;
    assert_eq!(deleted.status(), reqwest::StatusCode::SEE_OTHER);
    assert_eq!(rows(&db).await, [SEEDED[0]]);

    let traced = runique::auth::history::Entity::find()
        .all(&db)
        .await
        .unwrap();
    let keys: Vec<&str> = traced.iter().map(|entry| &*entry.object_pk).collect();
    assert_eq!(keys, [SECOND]);
}

#[tokio::test]
#[serial]
async fn a_grouped_action_reaches_every_checked_row() {
    let (model, db) = spawn().await;
    let client = signed_in(&model, SUPERUSER).await;
    let list = format!("{model}/list");
    let bulk = format!("{model}/bulk");
    let both = format!("{FIRST},{SECOND}");
    let send = async |ids: &str, action: &str| {
        post(
            &client,
            &list,
            &bulk,
            &[
                ("runique_form", "admin_bulk"),
                ("ids", ids),
                ("bulk_action", action),
                ("return_qs", ""),
            ],
        )
        .await
    };

    // One key that doesn't read refuses the whole action.
    send(&format!("{FIRST},111~2026-12-20"), "a0").await;
    assert_eq!(rows(&db).await, SEEDED);

    send(&both, "a0").await;
    assert_eq!(
        rows(&db).await,
        ["111|2026-12-20|1|0", "a/b,~?|2026-12-20|1|0"]
    );
    send(&both, "delete").await;
    assert!(rows(&db).await.is_empty());
}

/// Each column of the key has its right: one that isn't ticked is neither
/// shown on the pages nor written, and the row stays reachable.
#[tokio::test]
#[serial]
async fn a_column_of_the_key_follows_its_right() {
    let (model, db) = spawn().await;
    let client = signed_in(&model, ADMIN).await;
    let list = page(&client, &format!("{model}/list")).await;
    assert!(list.contains("2026-12-20"));
    assert!(!list.contains("a/b,~?"), "the guild isn't shown");

    let detail = page(&client, &format!("{model}/{SECOND}/detail")).await;
    assert!(detail.contains("2026-12-20"));
    assert!(!detail.contains("a/b,~?"), "the guild isn't shown");

    let create = format!("{model}/create");
    let refused = post(
        &client,
        &create,
        &create,
        &[
            ("guild", "333"),
            ("day", "2026-12-20"),
            ("slot", "1"),
            ("messages", "3"),
        ],
    )
    .await;
    assert_ne!(refused.status(), reqwest::StatusCode::SEE_OTHER);
    assert_eq!(rows(&db).await, SEEDED);
}
