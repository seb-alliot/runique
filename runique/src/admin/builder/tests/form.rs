use super::FormConfig;
use crate::auth::gate::test_support::fixtures::note::{Column, Entity};
#[test]
fn lists_using_names_exactly_the_lists_holding_the_column() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::Id, Column::OwnerId])
        .readonly([Column::OwnerId])
        .create_only([Column::Id])
        .labels([(Column::OwnerId, "Propriétaire")]);
    assert_eq!(
        form.lists_using("owner_id"),
        ["fields", "readonly", "labels"]
    );
    assert_eq!(form.lists_using("id"), ["fields", "create_only"]);
    assert!(form.lists_using("ghost").is_empty());
}

#[test]
fn readonly_and_labels_inside_fields_are_accepted() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::Id, Column::OwnerId])
        .readonly([Column::Id])
        .labels([(Column::OwnerId, "Propriétaire".to_string())]);
    assert!(form.validate().is_ok());
}

#[test]
fn a_readonly_column_outside_fields_is_refused() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::Id])
        .readonly([Column::OwnerId]);
    let error = form.validate().unwrap_err();
    assert!(error.contains("readonly"), "{error}");
    assert!(error.contains("owner_id"), "{error}");
}

#[test]
fn a_label_outside_fields_is_refused() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::Id])
        .labels([(Column::OwnerId, "Propriétaire".to_string())]);
    let error = form.validate().unwrap_err();
    assert!(error.contains("labels"), "{error}");
}
#[test]
fn create_only_inside_fields_is_accepted() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::OwnerId])
        .create_only([Column::OwnerId]);
    assert!(form.validate().is_ok());
}

#[test]
fn create_only_outside_fields_is_refused() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::Id])
        .create_only([Column::OwnerId]);
    let error = form.validate().unwrap_err();
    assert!(error.contains("create_only"), "{error}");
    assert!(error.contains("owner_id"), "{error}");
}

#[test]
fn a_column_both_readonly_and_create_only_is_refused() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::OwnerId])
        .readonly([Column::OwnerId])
        .create_only([Column::OwnerId]);
    let error = form.validate().unwrap_err();
    assert!(error.contains("both"), "{error}");
}

#[test]
fn label_of_returns_the_label_of_that_column_only() {
    let form = FormConfig::<Entity>::default()
        .fields([Column::Id, Column::OwnerId])
        .labels([(Column::OwnerId, "Propriétaire")]);
    assert_eq!(form.label_of("owner_id"), Some("Propriétaire"));
    assert_eq!(form.label_of("id"), None);
    assert_eq!(form.label_of("ghost"), None);
    assert_eq!(FormConfig::<Entity>::default().label_of("owner_id"), None);
}

/// The whole table of what each list writes, create and edit side by side.
#[test]
fn each_list_is_written_on_create_and_edit_as_declared() {
    let plain = FormConfig::<Entity>::default().fields([Column::OwnerId]);
    assert!(plain.writable_on_create("owner_id"));
    assert!(plain.writable_on_edit("owner_id"));

    let frozen = FormConfig::<Entity>::default()
        .fields([Column::OwnerId])
        .create_only([Column::OwnerId]);
    assert!(frozen.writable_on_create("owner_id"));
    assert!(!frozen.writable_on_edit("owner_id"));

    let shown = FormConfig::<Entity>::default()
        .fields([Column::OwnerId])
        .readonly([Column::OwnerId]);
    assert!(!shown.writable_on_create("owner_id"));
    assert!(!shown.writable_on_edit("owner_id"));
}
