use std::sync::Arc;

use axum::{
    Extension, Router,
    body::Body,
    extract::Request,
    http::{StatusCode, header},
    middleware::{self, Next},
    routing::get,
};
use tower::ServiceExt;

use super::admin_access;
use crate::{
    admin::router::routes::AdminState,
    auth::{
        gate::{AdminConstraint, test_support::fixtures::pk},
        permissions::{Groupe, rank::Rang},
        user::current_user::CurrentUser,
    },
};

fn user(rang: Rang, staff_group: bool) -> CurrentUser {
    CurrentUser {
        id: pk(1),
        username: "tester".into(),
        rang,
        groupes: if staff_group {
            vec![Groupe {
                id: 1,
                nom: "relecteurs".into(),
                is_staff: true,
                permissions: Vec::new(),
            }]
        } else {
            Vec::new()
        },
        droits: Vec::new(),
    }
}

async fn state(prefix: &str) -> Extension<Arc<AdminState>> {
    let mut config = crate::admin::config::AdminConfig::new();
    config.prefix = prefix.to_string();
    Extension(Arc::new(AdminState {
        paths: crate::admin::router::AdminPaths::new(&config.prefix),
        sheets: Default::default(),
        config: Arc::new(config),
        login_guard: None,
    }))
}

/// What a handler behind `admin_access` sees of the constraint.
async fn seen(req: Request) -> &'static str {
    if req.extensions().get::<AdminConstraint>().is_some() {
        "constrained"
    } else {
        "free"
    }
}

/// `admin_access` as the admin's router mounts it: after a layer that
/// stands for `load_admin_user` and puts the account (or nothing).
async fn call(
    router: Router,
    account: Option<CurrentUser>,
    prefix: &str,
    path: &str,
) -> (StatusCode, Option<String>, String) {
    let app = router
        .layer(middleware::from_fn(admin_access))
        .layer(middleware::from_fn(move |mut req: Request, next: Next| {
            let account = account.clone();
            async move {
                if let Some(account) = account {
                    req.extensions_mut().insert(account);
                }
                next.run(req).await
            }
        }))
        .layer(state(prefix).await);
    let resp = app
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let location = resp
        .headers()
        .get(header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    (
        status,
        location,
        crate::test_support::response_text(resp).await,
    )
}

/// The account the constraint carries, next to the one of the extension.
async fn who(req: Request) -> String {
    let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
    let ext = req.extensions().get::<CurrentUser>();
    match (carried, ext) {
        (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
            format!("{}:{}", c.id, c.username)
        }
        _ => "mismatch".to_string(),
    }
}

fn named(name: &str, id: u8, rang: Rang) -> CurrentUser {
    CurrentUser {
        id: pk(id),
        username: name.into(),
        ..user(rang, false)
    }
}

#[tokio::test]
async fn the_constraint_carries_the_admitted_account() {
    let router = || Router::new().route("/who", get(who));
    for (label, account, id, name) in [
        ("admin", named("alice", 2, Rang::Admin), 2, "alice"),
        ("dirigeant", named("bob", 3, Rang::Dirigeant), 3, "bob"),
        ("superuser", named("carol", 4, Rang::Superuser), 4, "carol"),
        (
            "staff group member",
            CurrentUser {
                id: pk(5),
                username: "dave".into(),
                ..user(Rang::Lambda, true)
            },
            5,
            "dave",
        ),
    ] {
        let (status, _, body) = call(router(), Some(account), "/admin", "/who").await;
        assert_eq!(status, StatusCode::OK, "{label}");
        assert_eq!(body, format!("{}:{name}", pk(id)), "{label}");
    }
}

#[tokio::test]
async fn the_constraint_never_carries_a_refused_account() {
    let router = Router::new().route("/who", get(who));
    let (status, _, body) = call(
        router,
        Some(named("eve", 6, Rang::Lambda)),
        "/admin",
        "/who",
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert!(
        !body.contains("eve") && !body.contains("mismatch"),
        "{body}"
    );
}

fn panel() -> Router {
    Router::new().route("/panel", get(seen))
}

#[tokio::test]
async fn every_account_with_admin_access_reaches_the_handler_constrained() {
    for (label, account) in [
        ("admin", user(Rang::Admin, false)),
        ("dirigeant", user(Rang::Dirigeant, false)),
        ("superuser", user(Rang::Superuser, false)),
        ("staff group member", user(Rang::Lambda, true)),
    ] {
        let (status, location, body) = call(panel(), Some(account), "/admin", "/panel").await;
        assert_eq!(status, StatusCode::OK, "{label}");
        assert_eq!(location, None, "{label}");
        assert_eq!(body, "constrained", "{label}");
    }
}

#[tokio::test]
async fn without_admin_access_the_login_is_shown_and_the_handler_not_reached() {
    for (label, account) in [
        ("anonymous", None),
        ("lambda without group", Some(user(Rang::Lambda, false))),
    ] {
        let (status, location, body) = call(panel(), account, "/admin", "/panel").await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{label}");
        assert_eq!(location.as_deref(), Some("/admin/login"), "{label}");
        assert!(
            !body.contains("constrained") && !body.contains("free"),
            "{label}"
        );
    }
}

#[tokio::test]
async fn the_login_redirect_follows_the_mount_prefix_without_double_slash() {
    let (_, location, _) = call(panel(), None, "/mnt/secret-admin/", "/panel").await;
    assert_eq!(location.as_deref(), Some("/mnt/secret-admin/login"));
}

/// No matched route: the request goes on untouched, the constraint is
/// not given to something the panel doesn't serve.
#[tokio::test]
async fn an_unmatched_path_gets_no_constraint() {
    let router = Router::new().fallback(seen);
    let (status, _, body) =
        call(router, Some(user(Rang::Admin, false)), "/admin", "/nowhere").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "free");
}
