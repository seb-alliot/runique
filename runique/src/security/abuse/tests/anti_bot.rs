use super::*;

#[test]
fn test_generate_field_name_is_hex16() {
    let name = generate_field_name();
    assert_eq!(name.len(), 16, "field name must be 16 hex chars");
    assert!(
        name.chars().all(|c| c.is_ascii_hexdigit()),
        "field name must be hex: {name}"
    );
}

#[test]
fn test_generate_field_name_is_random() {
    let names: std::collections::HashSet<String> = (0..20).map(|_| generate_field_name()).collect();
    assert!(names.len() > 1, "field names should be random");
}

#[test]
fn test_honeypot_field_name_clone() {
    let hp = HoneypotFieldName("abc123".to_string());
    let hp2 = hp.clone();
    assert_eq!(hp.0, hp2.0);
}
