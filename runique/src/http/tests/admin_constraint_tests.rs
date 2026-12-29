use std::sync::Arc;

use axum::{
    body::Body,
    extract::FromRequest,
    http::{Method, Request as HttpRequest},
};
use tower_sessions::{MemoryStore, Session};

use super::Request;
use crate::{
    aliases::AEngine,
    auth::{
        gate::{
            AdminConstraint,
            test_support::fixtures::{as_rank, pk},
        },
        permissions::rank::Rang,
        user::current_user::CurrentUser,
    },
    config::RuniqueConfig,
    engine::RuniqueEngine,
    forms::{
        form::{Forms, SaveMode},
        traits::runique_form::{FormAccess, RuniqueForm},
    },
    security::csrf::CsrfToken,
};

struct ProbeForm {
    form: Forms,
}

impl FormAccess for ProbeForm {
    fn register_fields(_form: &mut Forms) {}
    crate::impl_form_access!();
}

impl RuniqueForm for ProbeForm {}

async fn engine() -> AEngine {
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    Arc::new(RuniqueEngine::new(
        RuniqueConfig::default(),
        tera::Tera::default(),
        conn,
    ))
}

fn session() -> Session {
    Session::new(None, Arc::new(MemoryStore::default()), None)
}

fn csrf() -> CsrfToken {
    CsrfToken("ab".repeat(32))
}

/// The account a form is gated as, `None` when it is open.
fn gated_as(policy: &SaveMode) -> Option<crate::schema::pk_type::Pk> {
    match policy {
        SaveMode::Gated { user } => Some(crate::schema::pk_type::copy_pk(&user.id)),
        SaveMode::Open => None,
    }
}

/// The extractor's input: every extension Runique's own layers put, and the
/// constraint carrying `constrained` when given.
async fn extracted(method: Method, constrained: Option<CurrentUser>) -> Request {
    let engine = engine().await;
    let mut http = HttpRequest::builder()
        .method(method)
        .uri("/page")
        .body(Body::empty())
        .unwrap();
    let ext = http.extensions_mut();
    ext.insert(engine.clone());
    ext.insert(csrf());
    ext.insert(session());
    if let Some(user) = constrained {
        ext.insert(AdminConstraint(Arc::new(user)));
    }
    Request::from_request(http, &())
        .await
        .unwrap_or_else(|_| panic!("extraction failed"))
}

#[tokio::test]
async fn a_request_built_by_hand_is_not_constrained() {
    let req = Request::new(engine().await, session(), csrf(), Method::GET);
    assert!(req.admin_constraint.is_none());
}

#[tokio::test]
async fn the_extension_makes_the_extracted_request_constrained_as_its_account() {
    let req = extracted(Method::GET, Some(as_rank(7, Rang::Admin))).await;
    assert_eq!(
        req.admin_constraint.clone().as_ref().map(|u| u.id),
        Some(pk(7))
    );
}

#[tokio::test]
async fn without_the_extension_the_extracted_request_is_not_constrained() {
    assert!(
        extracted(Method::GET, None)
            .await
            .admin_constraint
            .is_none()
    );
}

#[tokio::test]
async fn a_constrained_request_builds_forms_gated_as_its_account() {
    let mut req = Request::new(engine().await, session(), csrf(), Method::GET);
    req.admin_constraint = Some(Arc::new(as_rank(7, Rang::Admin)));
    let form = req.form::<ProbeForm>("probe");
    assert_eq!(gated_as(&form.forms().save_mode), Some(pk(7)));
}

#[tokio::test]
async fn an_unconstrained_request_builds_open_forms() {
    let req = Request::new(engine().await, session(), csrf(), Method::GET);
    let form = req.form::<ProbeForm>("probe");
    assert_eq!(gated_as(&form.forms().save_mode), None);
}

/// The handler can change `req.user`; the form is still gated as the
/// account the middleware checked.
#[tokio::test]
async fn changing_req_user_does_not_change_the_gated_account() {
    let mut req = extracted(Method::GET, Some(as_rank(7, Rang::Admin))).await;
    req.user = Some(as_rank(9, Rang::Admin));
    let form = req.form::<ProbeForm>("probe");
    assert_eq!(gated_as(&form.forms().save_mode), Some(pk(7)));
}

/// A signed-in user outside the constraint gives an open form.
#[tokio::test]
async fn a_user_without_the_constraint_builds_open_forms() {
    let mut req = extracted(Method::GET, None).await;
    req.user = Some(as_rank(9, Rang::Admin));
    let form = req.form::<ProbeForm>("probe");
    assert_eq!(gated_as(&form.forms().save_mode), None);
}

/// Both policies through the real extraction path, extension to form.
#[tokio::test]
async fn the_policy_follows_the_extension_end_to_end() {
    let gated = extracted(Method::GET, Some(as_rank(7, Rang::Admin)))
        .await
        .form::<ProbeForm>("probe");
    assert_eq!(gated_as(&gated.forms().save_mode), Some(pk(7)));
    let open = extracted(Method::GET, None)
        .await
        .form::<ProbeForm>("probe");
    assert_eq!(gated_as(&open.forms().save_mode), None);
}
