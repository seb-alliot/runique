use super::*;
use crate::forms::fields::{MediaField, TextField, generic::GenericField};

#[test]
fn a_field_neither_readonly_nor_disabled_is_not_locked() {
    assert!(!TextField::text("t").is_locked());
}

#[test]
fn a_readonly_field_is_locked() {
    let mut field = TextField::text("t");
    field.set_readonly(true, None);
    assert!(field.is_locked());
}

#[test]
fn a_disabled_field_is_locked() {
    let mut field = TextField::text("t");
    field.set_disabled(true, None);
    assert!(field.is_locked());
}

#[test]
fn a_field_readonly_false_is_not_locked() {
    let mut field = TextField::text("t");
    field.set_readonly(false, None);
    field.set_disabled(false, None);
    assert!(!field.is_locked());
}

#[test]
fn readonly_does_not_hide_disabled_and_the_reverse() {
    let mut field = TextField::text("t");
    field.set_readonly(false, None);
    field.set_disabled(true, None);
    assert!(field.is_locked());
    let mut field = TextField::text("t");
    field.set_readonly(true, None);
    field.set_disabled(false, None);
    assert!(field.is_locked());
}

// The lock is the typed flag: nothing left in `extra_context` decides it.
#[test]
fn extra_context_neither_locks_nor_unlocks_a_field() {
    let mut field = TextField::text("t");
    field
        .base
        .extra_context
        .insert("readonly".into(), json!({"choice": true}));
    assert!(!field.is_locked());
    field.set_disabled(true, Some("why"));
    field
        .base
        .extra_context
        .insert("disabled".into(), json!({"choice": false}));
    assert!(field.is_locked());
    assert_eq!(field.base.disabled.message.as_deref(), Some("why"));
    assert_eq!(
        field.to_json_disabled(),
        json!({"choice": true, "message": "why"})
    );
}

#[test]
fn a_locked_state_survives_the_generic_wrapper() {
    let mut field: GenericField = TextField::text("t").into();
    assert!(!field.is_locked());
    field.set_readonly(true, None);
    assert!(field.is_locked());
}

#[test]
fn a_text_field_does_not_keep_its_column_when_empty() {
    assert!(!TextField::text("t").keeps_when_empty());
}

#[test]
fn a_password_keeps_its_column_when_empty() {
    assert!(TextField::password("p").keeps_when_empty());
}

#[test]
fn a_file_keeps_its_column_when_empty() {
    assert!(MediaField::image("f").keeps_when_empty());
}

// A form stores its fields wrapped in a `GenericField`.
#[test]
fn the_generic_wrapper_keeps_the_answer_of_the_field_it_wraps() {
    let file: GenericField = MediaField::image("f").into();
    assert!(file.keeps_when_empty());
    let password: GenericField = TextField::password("p").into();
    assert!(password.keeps_when_empty());
    let text: GenericField = TextField::text("t").into();
    assert!(!text.keeps_when_empty());
}

// The staging marker in a name proves nothing: the file has to be one
// this request staged, resolved on disk.
#[tokio::test]
async fn a_path_is_staged_only_when_it_is_a_file_this_request_staged() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = crate::config::static_files::TestMedia::new();
    let staged = media.staged("a.png", b"x");
    assert!(is_staged_path(&staged));
    assert!(
        is_staged_path(&format!("elsewhere.txt, {staged}")),
        "one staged part among several"
    );

    let missing = media.staging.join("missing.png");
    assert!(
        !is_staged_path(&missing.to_string_lossy()),
        "names a staging folder, but no such file"
    );
    let marked = media.root.join("x.staging-y.png");
    std::fs::write(&marked, b"x").unwrap();
    assert!(
        !is_staged_path(&marked.to_string_lossy()),
        "a real file whose name only carries the marker"
    );
    assert!(!is_staged_path("/etc/passwd"), "no marker at all");
    assert!(!is_staged_path(""));
}
