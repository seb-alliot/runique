use super::{Forms, SaveMode};

#[test]
fn a_form_starts_open() {
    assert!(matches!(Forms::new("csrf").save_mode, SaveMode::Open));
}

// `(force_invalid, validated, has_errors)` -> allowed: only a validated form,
// not force-invalidated and without an error, may be saved.
#[test]
fn a_form_may_be_saved_only_validated_unforced_and_without_error() {
    let cases = [
        (false, true, false, true),
        (true, true, false, false),
        (false, false, false, false),
        (false, true, true, false),
        (true, false, false, false),
        (true, true, true, false),
        (false, false, true, false),
        (true, false, true, false),
    ];
    for (force_invalid, validated, errors, allowed) in cases {
        let mut form = Forms::new("csrf");
        form.force_invalid = force_invalid;
        form.validated = validated;
        if errors {
            form.errors.push("refused".to_string());
        }
        assert_eq!(
            form.is_save_allowed(),
            allowed,
            "force_invalid={force_invalid} validated={validated} errors={errors}"
        );
    }
}

#[test]
fn a_field_error_alone_forbids_the_save() {
    use crate::forms::fields::TextField;

    let mut form = Forms::new("csrf");
    form.field(&TextField::text("name"));
    form.validated = true;
    assert!(form.is_save_allowed());
    form.fields
        .get_mut("name")
        .unwrap()
        .set_error("bad".to_string());
    assert!(!form.is_save_allowed());
}

#[test]
fn a_form_starts_without_a_name_and_set_name_keeps_it() {
    let mut form = Forms::new("csrf");
    assert_eq!(form.name, None);
    form.set_name("article");
    assert_eq!(form.name, Some("article"));
}
