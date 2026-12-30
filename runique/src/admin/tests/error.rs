use super::*;
use crate::translation::t;

/// Without the layer that redirects it, a refusal is a bare 403: nothing of
/// the page leaks.
#[test]
fn a_refusal_is_a_403_carrying_its_sentence() {
    let mut response = AdminError::from(RefusalReason::NotFound).into_response();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let carried: RefusedSentence = response.extensions_mut().remove().unwrap();
    assert_eq!(
        carried.0,
        t(runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED)
    );
}

/// A failure of the database never becomes a refusal on its way to the page.
#[test]
fn a_database_failure_is_an_error_page() {
    let error = AdminError::from(GateError::from(DbErr::Custom("down".into())));
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(response.extensions().get::<RefusedSentence>().is_none());
    assert!(response.extensions().get::<Arc<ErrorContext>>().is_some());
}

#[test]
fn an_unknown_resource_is_a_404() {
    let response = AdminError::unknown_resource("nothing").into_response();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
