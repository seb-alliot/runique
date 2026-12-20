//! `admin_from_form` / `admin_partial_update`: form data into the entity.
//! A value that can't be read is an error the admin shows on the form. It
//! used to be replaced by a default (`0`, empty, unchanged) without a word.
use runique::{forms::FormDataError, sea_orm::ActiveValue, utils::aliases::StrMap};

mod items {
    use runique::prelude::*;

    model! {
        Item,
        table: "conv_items",
        pk: id => i32,
        {
            qty: int [required],
            note: int [nullable],
            title: text [required],
            secret: password [nullable],
            photo: image [nullable, upload_to: "photos/"],
            active: bool,
            level: int [default: 5],
            kind: text [default: "draft"],
        }
    }
}

fn data(pairs: &[(&str, &str)]) -> StrMap {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn an_unreadable_value_is_an_error_not_a_default() {
    let err = items::admin_from_form(&data(&[("qty", "abc"), ("title", "t")]), None).unwrap_err();
    assert_eq!(err, FormDataError::Invalid("qty".into()));
}

#[test]
fn a_missing_required_number_is_an_error_not_zero() {
    let err = items::admin_from_form(&data(&[("title", "t")]), None).unwrap_err();
    assert_eq!(err, FormDataError::Required("qty".into()));
}

#[test]
fn optional_and_text_and_bool_keep_their_empty_meaning() {
    let model =
        items::admin_from_form(&data(&[("qty", "3"), ("title", ""), ("note", "")]), None).unwrap();
    assert_eq!(model.qty, ActiveValue::Set(3));
    assert_eq!(
        model.note,
        ActiveValue::Set(None),
        "sent empty, nullable: NULL"
    );
    assert_eq!(model.title, ActiveValue::Set(String::new()));
    assert_eq!(
        model.active,
        ActiveValue::Set(false),
        "unchecked box isn't sent"
    );
}

/// A column the form doesn't have is left out of the write when it has a
/// default or allows NULL: an INSERT gets the database default, an UPDATE
/// keeps the stored value. It used to be written as `""` / `NULL`.
#[test]
fn a_column_missing_from_the_form_is_left_out_when_it_has_a_default() {
    let model = items::admin_from_form(&data(&[("qty", "3"), ("title", "t")]), None).unwrap();
    assert!(matches!(model.level, ActiveValue::NotSet), "int default");
    assert!(matches!(model.kind, ActiveValue::NotSet), "text default");
    assert!(matches!(model.note, ActiveValue::NotSet), "nullable");
}

#[test]
fn a_column_with_a_default_sent_with_a_value_is_written() {
    let model = items::admin_from_form(
        &data(&[
            ("qty", "3"),
            ("title", "t"),
            ("level", "9"),
            ("kind", "final"),
        ]),
        None,
    )
    .unwrap();
    assert_eq!(model.level, ActiveValue::Set(9));
    assert_eq!(model.kind, ActiveValue::Set("final".to_string()));
}

#[test]
fn a_required_column_without_default_stays_required_when_missing() {
    let err = items::admin_from_form(&data(&[("title", "t")]), None).unwrap_err();
    assert_eq!(err, FormDataError::Required("qty".into()));
    let model = items::admin_from_form(&data(&[("qty", "3")]), None).unwrap();
    assert_eq!(
        model.active,
        ActiveValue::Set(false),
        "an unchecked box isn't sent"
    );
}

#[test]
fn nothing_uploaded_or_typed_leaves_the_stored_value() {
    let model = items::admin_from_form(&data(&[("qty", "3"), ("secret", ""), ("photo", "")]), None)
        .unwrap();
    assert!(
        matches!(model.secret, ActiveValue::NotSet),
        "no new password typed"
    );
    assert!(matches!(model.photo, ActiveValue::NotSet), "no new upload");
}

#[test]
fn a_password_is_hashed_and_a_hash_refused() {
    let typed =
        items::admin_from_form(&data(&[("qty", "1"), ("secret", "hunter2")]), None).unwrap();
    let ActiveValue::Set(Some(stored)) = typed.secret else {
        panic!("password set");
    };
    assert!(stored.starts_with("$argon2"), "hashed: {stored}");

    let sent = data(&[("qty", "1"), ("secret", &stored)]);
    let refused = FormDataError::Password("secret".into());
    assert_eq!(items::admin_from_form(&sent, None).unwrap_err(), refused);
    assert_eq!(items::admin_partial_update(&sent, 1).unwrap_err(), refused);
}

/// The hash stays in the row: neither its JSON nor its `Debug` carries it.
#[test]
fn a_password_hash_is_neither_serialized_nor_printed() {
    let row = items::Model {
        id: 1,
        qty: 3,
        title: "t".into(),
        active: true,
        note: None,
        secret: Some("$argon2-HASH".into()),
        photo: None,
        level: 5,
        kind: "draft".into(),
    };
    let json = serde_json::to_value(&row).unwrap();
    assert!(json.get("secret").is_none(), "{json}");
    assert_eq!(json["title"], "t");
    let shown = format!("{row:?}");
    assert!(!shown.contains("HASH"), "{shown}");
    assert!(shown.contains(r#"title: "t""#), "{shown}");
}

#[test]
fn partial_update_only_touches_what_is_sent() {
    let model = items::admin_partial_update(&data(&[("note", "7")]), 1).unwrap();
    assert_eq!(model.note, ActiveValue::Set(Some(7)));
    assert!(matches!(model.qty, ActiveValue::NotSet));
    assert!(matches!(model.title, ActiveValue::NotSet));

    let err = items::admin_partial_update(&data(&[("qty", "x")]), 1).unwrap_err();
    assert_eq!(err, FormDataError::Invalid("qty".into()));
}

// Written from cargo-mutants survivors (2026-10-08): the message is what the
// admin shows on the form (through `DbErr::Custom`), so it must name the field.
#[test]
fn test_form_data_errors_name_their_field() {
    for err in [
        FormDataError::Invalid("qty".into()),
        FormDataError::Required("qty".into()),
        FormDataError::Password("secret".into()),
    ] {
        let field = match &err {
            FormDataError::Invalid(f) | FormDataError::Required(f) | FormDataError::Password(f) => {
                f.clone()
            }
            FormDataError::PasswordRefused { field, .. } => field.clone(),
        };
        let shown = err.to_string();
        assert!(shown.contains(&field), "{shown}");
        assert!(
            runique::sea_orm::DbErr::from(err)
                .to_string()
                .contains(&field),
            "the admin sees the same message"
        );
    }
    assert_ne!(
        FormDataError::Invalid("qty".into()).to_string(),
        FormDataError::Required("qty".into()).to_string()
    );
}

/// `model!{}` publishes its password fields as the admin's secret columns.
#[cfg(feature = "admin")]
#[test]
fn a_password_field_is_secret_for_the_admin() {
    use runique::{auth::meta::ModelMeta, sea_orm::IdenStatic};
    let names: Vec<&str> = <items::Entity as ModelMeta>::SECRET
        .iter()
        .map(|c| c.as_str())
        .collect();
    assert_eq!(names, ["secret"]);
}
