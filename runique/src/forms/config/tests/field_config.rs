use super::*;

fn field(type_field: &str) -> FieldConfig {
    let mut field = FieldConfig::new("f", type_field, Field::Text);
    field.value = "typed-text".into();
    field
}

#[test]
fn debug_shows_no_value() {
    for type_field in ["text", "hidden", "password"] {
        assert!(!format!("{:?}", field(type_field)).contains("typed-text"));
    }
}

#[test]
fn only_a_password_is_serialized_without_its_value() {
    let shown = |field: &FieldConfig| serde_json::to_value(field).unwrap()["value"].clone();
    assert_eq!(shown(&field("text")), "typed-text");
    assert_eq!(shown(&field("password")), "");
    let mut key = field("text");
    key.mark_password();
    assert_eq!(shown(&key), "");
}

/// A field added to the struct must be added to `Serialize` too.
#[test]
fn what_is_serialized_is_read_back() {
    let json = serde_json::to_value(field("text")).unwrap();
    let read: FieldConfig = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap(), json);
}
