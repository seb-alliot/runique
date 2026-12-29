use sea_orm::DbErr;

use super::Forms;
use crate::{forms::fields::TextField, translation::t};

/// A form whose one field is the text `name`.
pub(super) fn form_with(name: &str) -> Forms {
    let mut form = Forms::new("csrf");
    form.field(&TextField::text(name));
    form
}

#[test]
fn a_custom_sentence_is_kept_whole() {
    let mut form = form_with("email");
    let sentence = r#"duplicate key value violates unique constraint "users_email_key""#;
    form.database_error(&DbErr::Custom(sentence.into()));
    assert!(form.fields()["email"].error().is_none());
    assert_eq!(form.errors, vec![sentence.to_string()]);
}

#[test]
fn an_error_without_a_driver_code_is_a_generic_sentence() {
    let mut form = form_with("email");
    form.database_error(&DbErr::RecordNotFound("eihwaz_users".into()));
    assert!(form.fields()["email"].error().is_none());
    assert_eq!(
        form.errors,
        vec![t(runique_i18n::keys::framework::forms::error::DB).into_owned()]
    );
    assert!(!form.errors[0].contains("eihwaz"));
}
