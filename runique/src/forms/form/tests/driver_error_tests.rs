use std::sync::Arc;

use sea_orm::{
    DbErr, RuntimeErr,
    sqlx::error::{DatabaseError, ErrorKind},
};

use super::database_error_tests::form_with;
use crate::{
    forms::fields::TextField,
    translation::{t, tf},
};

#[derive(Debug)]
struct FakeDb {
    kind: ErrorKind,
    message: &'static str,
    constraint: Option<&'static str>,
}

impl std::fmt::Display for FakeDb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message)
    }
}

impl std::error::Error for FakeDb {}

impl DatabaseError for FakeDb {
    fn message(&self) -> &str {
        self.message
    }

    fn constraint(&self) -> Option<&str> {
        self.constraint
    }

    fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
        self
    }

    fn as_error_mut(&mut self) -> &mut (dyn std::error::Error + Send + Sync + 'static) {
        self
    }

    fn into_error(self: Box<Self>) -> Box<dyn std::error::Error + Send + Sync + 'static> {
        self
    }

    fn kind(&self) -> ErrorKind {
        match &self.kind {
            ErrorKind::UniqueViolation => ErrorKind::UniqueViolation,
            ErrorKind::ForeignKeyViolation => ErrorKind::ForeignKeyViolation,
            ErrorKind::NotNullViolation => ErrorKind::NotNullViolation,
            ErrorKind::CheckViolation => ErrorKind::CheckViolation,
            ErrorKind::ExclusionViolation => ErrorKind::ExclusionViolation,
            _ => ErrorKind::Other,
        }
    }
}

fn driver(kind: ErrorKind, message: &'static str, constraint: Option<&'static str>) -> DbErr {
    DbErr::Exec(RuntimeErr::SqlxError(Arc::new(
        sea_orm::sqlx::Error::Database(Box::new(FakeDb {
            kind,
            message,
            constraint,
        })),
    )))
}

fn hides(shown: &str, engine: &str) {
    assert!(!shown.contains(engine), "{shown}");
    assert!(!shown.contains("Execution Error"), "{shown}");
}

#[test]
fn a_unique_violation_lands_on_the_named_field_for_each_engine() {
    let cases = [
        (
            r#"duplicate key value violates unique constraint "users_email_key""#,
            None,
        ),
        ("UNIQUE constraint failed: users.email", None),
        ("Duplicate entry 'a@b.c' for key 'users.email'", None),
    ];
    for (message, constraint) in cases {
        let mut form = form_with("email");
        form.database_error(&driver(ErrorKind::UniqueViolation, message, constraint));
        let shown = form.fields()["email"].error().unwrap();
        assert_eq!(
            shown,
            &tf(
                runique_i18n::keys::framework::forms::error::UNIQUE_FIELD_TAKEN,
                &["email"]
            )
        );
        assert!(form.errors.is_empty(), "{message}");
        hides(shown, "a@b.c");
        hides(shown, "duplicate");
        hides(shown, "UNIQUE");
    }
}

#[test]
fn the_field_is_the_segment_before_key() {
    let mut form = form_with("title");
    form.field(&TextField::text("item"));
    form.database_error(&driver(
        ErrorKind::UniqueViolation,
        r#"duplicate key value violates unique constraint "site_page_menu_item_title_key""#,
        Some("site_page_menu_item_title_key"),
    ));
    assert!(form.fields()["title"].error().is_some());
    assert!(form.fields()["item"].error().is_none());
}

// A primary or foreign key is not a field's unique constraint, whatever
// its name holds: `roles` and `id` are fields here, and stay untouched.
#[test]
fn a_primary_or_foreign_key_constraint_names_no_field() {
    let cases = [
        (
            r#"duplicate key value violates unique constraint "user_roles_pkey""#,
            "user_roles_pkey",
            "roles",
        ),
        (
            r#"insert violates foreign key constraint "orders_user_id_fkey""#,
            "orders_user_id_fkey",
            "id",
        ),
    ];
    for (message, constraint, field) in cases {
        let mut form = form_with(field);
        form.database_error(&driver(
            ErrorKind::UniqueViolation,
            message,
            Some(constraint),
        ));
        assert!(form.fields()[field].error().is_none(), "{constraint}");
        assert_eq!(
            form.errors,
            vec![
                t(runique_i18n::keys::framework::forms::error::UNIQUE_CONSTRAINT_VIOLATED)
                    .into_owned()
            ],
            "{constraint}"
        );
    }
}

#[test]
fn a_plain_key_constraint_names_its_field() {
    let cases = [
        ("user_roles_key", "roles"),
        ("users_email_key", "email"),
        ("user_roles_pkeyx", "roles"),
    ];
    for (constraint, field) in cases {
        let mut form = form_with(field);
        form.database_error(&driver(
            ErrorKind::UniqueViolation,
            "unique violation",
            Some(constraint),
        ));
        assert_eq!(
            form.fields()[field].error(),
            Some(&tf(
                runique_i18n::keys::framework::forms::error::UNIQUE_FIELD_TAKEN,
                &[field]
            )),
            "{constraint}"
        );
        assert!(form.errors.is_empty(), "{constraint}");
    }
}

#[test]
fn a_unique_violation_without_a_column_is_global() {
    let mut form = form_with("email");
    form.database_error(&driver(
        ErrorKind::UniqueViolation,
        "unique violation",
        None,
    ));
    assert!(form.fields()["email"].error().is_none());
    assert_eq!(
        form.errors,
        vec![
            t(runique_i18n::keys::framework::forms::error::UNIQUE_CONSTRAINT_VIOLATED).into_owned()
        ]
    );
    hides(&form.errors[0], "unique violation");
}

#[test]
fn each_other_class_is_one_sentence_and_hides_the_engine_text() {
    let secret = "table eihwaz_users column password value 'x'";
    let cases = [
        (
            ErrorKind::ForeignKeyViolation,
            runique_i18n::keys::framework::forms::error::DB_FOREIGN_KEY,
        ),
        (
            ErrorKind::NotNullViolation,
            runique_i18n::keys::framework::forms::error::DB_NOT_NULL,
        ),
        (
            ErrorKind::CheckViolation,
            runique_i18n::keys::framework::forms::error::DB_CHECK,
        ),
        (
            ErrorKind::ExclusionViolation,
            runique_i18n::keys::framework::forms::error::DB_CHECK,
        ),
        (
            ErrorKind::Other,
            runique_i18n::keys::framework::forms::error::DB,
        ),
    ];
    for (kind, key) in cases {
        let mut form = form_with("email");
        form.database_error(&driver(kind, secret, None));
        assert!(form.fields()["email"].error().is_none(), "{key}");
        assert_eq!(form.errors, vec![t(key).into_owned()], "{key}");
        hides(&form.errors[0], "eihwaz_users");
        hides(&form.errors[0], "password");
    }
}
