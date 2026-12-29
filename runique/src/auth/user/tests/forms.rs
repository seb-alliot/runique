use super::*;

/// Who answers for a group, and who took it back, are the gate's to write.
#[test]
fn a_groups_form_carries_its_name_and_flags_never_its_manager() {
    let mut form = Forms::new("");
    <GroupModelForm as FormAccess>::register_fields(&mut form);
    for field in ["name", "is_staff", "is_active"] {
        assert!(form.fields().contains_key(field), "{field}");
    }
    for column in ["manager_id", "taken_back_by"] {
        assert!(!form.fields().contains_key(column), "{column}");
    }
}
